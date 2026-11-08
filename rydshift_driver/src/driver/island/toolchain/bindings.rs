//! The bindings of WASI's first preview that the standard library calls through, made as wide as
//! the target's pointers. The generated crate passes every pointer and size as an `i32`, which is
//! all of one on a 32-bit target and half of one on a 64-bit target; what wasi-libc declares of
//! each import says which of its arguments are a pointer or a size, and the bindings are made to
//! declare and pass those as a `usize`, as wasi-libc's own calls of the same imports do.

use std::collections::BTreeMap;

/// The module the imports are of, as both sides name it.
const MODULE: &str = "wasi_snapshot_preview1";
/// How wasi-libc names its declaration of an import of the module.
const DECLARED: &str = "__imported_wasi_snapshot_preview1_";

/// How wasi-libc declares an argument of an import.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Argument {
    Int32,
    Int64,
    /// A pointer or a size, as wide as a pointer.
    Size,
}

impl Argument {
    fn parse(declaration: &str) -> Result<Argument, String> {
        let ty = declaration.split_whitespace().next().unwrap_or_default();
        match ty {
            "int32_t" => Ok(Argument::Int32),
            "int64_t" => Ok(Argument::Int64),
            "__wasi_size_t" => Ok(Argument::Size),
            _ => Err(format!(
                "rydshift: wasi-libc declares an argument of WASI as `{declaration}`, which the island's bindings have no width for"
            )),
        }
    }

    /// The Rust type of the argument in the bindings.
    const fn rust(self) -> &'static str {
        match self {
            Argument::Int32 => "i32",
            Argument::Int64 => "i64",
            Argument::Size => "usize",
        }
    }
}

/// The text inside the parentheses that open at the start of `text`, and what follows them.
fn parenthesized(text: &str) -> Option<(&str, &str)> {
    let mut depth = 0_usize;
    for (at, character) in text.char_indices() {
        match character {
            '(' => depth = depth.checked_add(1)?,
            ')' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    let inner = text.get(1..at)?;
                    let rest = text.get(at.checked_add(1)?..)?;
                    return Some((inner, rest));
                }
            }
            _ => {}
        }
    }
    None
}

/// The parts of `list` between its commas outside any parentheses, trimmed, without empty ones.
fn listed(list: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0_i32;
    let mut start = 0;
    for (at, character) in list.char_indices() {
        match character {
            '(' => depth = depth.saturating_add(1),
            ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                parts.extend(list.get(start..at));
                start = at.saturating_add(1);
            }
            _ => {}
        }
    }
    parts.extend(list.get(start..));
    parts
        .into_iter()
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect()
}

/// Each import of the module that wasi-libc's `__wasilibc_real.c` declares, with its arguments.
fn declared(source: &str) -> Result<BTreeMap<&str, Vec<Argument>>, String> {
    let mut imports = BTreeMap::new();
    for (_, after) in source.match_indices(DECLARED).filter_map(|(at, _)| {
        source
            .get(at.checked_add(DECLARED.len())?..)
            .map(|after| (at, after))
    }) {
        let name_end = after
            .find(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
            .unwrap_or(after.len());
        let (name, rest) = after.split_at_checked(name_end).unwrap_or_default();
        let Some((arguments, following)) = parenthesized(rest) else {
            continue;
        };
        // A call of the import is not its declaration, which its attributes follow.
        if !following.trim_start().starts_with("__attribute__") {
            continue;
        }
        let arguments = listed(arguments)
            .into_iter()
            .filter(|argument| *argument != "void")
            .map(Argument::parse)
            .collect::<Result<Vec<_>, _>>()?;
        imports.insert(name, arguments);
    }
    if imports.is_empty() {
        return Err(format!(
            "rydshift: wasi-libc's `__wasilibc_real.c` declares no import of `{MODULE}`"
        ));
    }
    Ok(imports)
}

/// `generated`, the bindings of the `wasip1` crate, made as wide as the target's pointers by what
/// `libc`, wasi-libc's `__wasilibc_real.c`, declares of each import.
pub(super) fn widened(generated: &str, libc: &str) -> Result<String, String> {
    let imports = declared(libc)?;
    let marker = format!("#[link(wasm_import_module = \"{MODULE}\")]");
    let Some(at) = generated.find(&marker) else {
        return Err(format!(
            "rydshift: the standard library's `wasip1` crate has no imports of `{MODULE}`"
        ));
    };
    let (wrappers, externs) = generated.split_at_checked(at).unwrap_or_default();
    let wrappers = rewritten(wrappers, &format!("{MODULE}::"), |name, arguments| {
        called(name, arguments, &imports)
    })?;
    let externs = rewritten(externs, "pub fn ", |name, parameters| {
        declaration(name, parameters, &imports)
    })?;
    // A result read back through the pointer it was written at is read at that pointer, not at
    // its low half.
    let wrappers = wrappers.replace(" as i32 as *const ", " as *const ");
    if wrappers.contains(" as i32 as *") {
        return Err(
            "rydshift: the standard library's `wasip1` crate narrows a pointer the island's bindings do not widen"
                .to_owned(),
        );
    }
    Ok(format!("{wrappers}{externs}"))
}

/// `text` with each parenthesized list after `prefix` and a name replaced by what `replace`
/// makes of the name and the list.
fn rewritten(
    text: &str,
    prefix: &str,
    replace: impl Fn(&str, &str) -> Result<String, String>,
) -> Result<String, String> {
    let mut written = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(prefix) {
        let (before, from) = rest.split_at_checked(at).unwrap_or_default();
        written.push_str(before);
        let after = from.get(prefix.len()..).unwrap_or_default();
        let name_end = after
            .find(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
            .unwrap_or(after.len());
        let (name, tail) = after.split_at_checked(name_end).unwrap_or_default();
        match parenthesized(tail).filter(|_| tail.starts_with('(')) {
            Some((list, following)) => {
                written.push_str(prefix);
                written.push_str(name);
                written.push('(');
                written.push_str(&replace(name, list)?);
                written.push(')');
                rest = following;
            }
            None => {
                written.push_str(prefix);
                rest = after;
            }
        }
    }
    written.push_str(rest);
    Ok(written)
}

/// The arguments of a call of the import `name`, each a pointer or a size passed as a `usize`.
fn called(
    name: &str,
    arguments: &str,
    imports: &BTreeMap<&str, Vec<Argument>>,
) -> Result<String, String> {
    let parts = listed(arguments);
    let Some(declared) = imports.get(name) else {
        // An import wasi-libc does not declare passes no pointer, or the bindings could not be
        // widened without saying which.
        if parts.iter().any(|part| {
            ["as_ptr", "as_mut_ptr", ".len()"]
                .iter()
                .any(|marker| part.contains(marker))
        }) {
            return Err(format!(
                "rydshift: the WASI import `{name}` takes a pointer, and wasi-libc declares no width for it"
            ));
        }
        return Ok(arguments.to_owned());
    };
    if parts.len() != declared.len() {
        return Err(format!(
            "rydshift: the standard library calls the WASI import `{name}` with {} arguments, and wasi-libc declares {}",
            parts.len(),
            declared.len()
        ));
    }
    let widened = parts
        .iter()
        .zip(declared)
        .map(|(part, argument)| match argument {
            Argument::Size => part
                .strip_suffix(" as i32")
                .map(|value| format!("{value} as usize"))
                .ok_or_else(|| {
                    format!("rydshift: the standard library passes `{part}` to the WASI import `{name}` as other than an `i32`")
                }),
            Argument::Int32 | Argument::Int64 => Ok((*part).to_owned()),
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(widened.join(", "))
}

/// The parameters of the declaration of the import `name`, each as wide as wasi-libc's.
fn declaration(
    name: &str,
    parameters: &str,
    imports: &BTreeMap<&str, Vec<Argument>>,
) -> Result<String, String> {
    let parts = listed(parameters);
    let Some(declared) = imports.get(name) else {
        return Ok(parameters.to_owned());
    };
    if parts.len() != declared.len() {
        return Err(format!(
            "rydshift: the standard library declares the WASI import `{name}` with {} parameters, and wasi-libc with {}",
            parts.len(),
            declared.len()
        ));
    }
    let widened = parts
        .iter()
        .zip(declared)
        .map(|(part, argument)| {
            let (parameter, ty) = part.split_once(':').unwrap_or((part, ""));
            match (ty.trim(), argument) {
                ("i32", Argument::Int32 | Argument::Size) | ("i64", Argument::Int64) => {
                    Ok(format!("{}: {}", parameter.trim(), argument.rust()))
                }
                (other, _) => Err(format!(
                    "rydshift: the standard library declares a parameter of the WASI import `{name}` as `{other}`, and wasi-libc as {}",
                    argument.rust()
                )),
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(widened.join(", "))
}

#[cfg(test)]
mod tests {
    use super::widened;

    const LIBC: &str = r#"
int32_t __imported_wasi_snapshot_preview1_fd_write(
    int32_t arg0,
    __wasi_size_t arg1,
    __wasi_size_t arg2,
    __wasi_size_t arg3
) __attribute__((
    __import_module__("wasi_snapshot_preview1"),
    __import_name__("fd_write")
));

__wasi_errno_t __wasi_fd_write(__wasi_fd_t fd, const __wasi_ciovec_t *iovs, size_t iovs_len, __wasi_size_t *retptr0) {
    int32_t ret = __imported_wasi_snapshot_preview1_fd_write(
        (int32_t) fd, (__wasi_size_t) iovs, (__wasi_size_t) iovs_len, (__wasi_size_t) retptr0);
    return (uint16_t) ret;
}

_Noreturn void __imported_wasi_snapshot_preview1_proc_exit(int32_t arg0)
    __attribute__((__import_module__("wasi_snapshot_preview1"), __import_name__("proc_exit")));
"#;

    const GENERATED: &str = r#"pub unsafe fn fd_write(fd: Fd, iovs: CiovecArray<'_>) -> Result<Size, Errno> {
    let mut rp0 = MaybeUninit::<Size>::uninit();
    let ret = wasi_snapshot_preview1::fd_write(
        fd as i32,
        iovs.as_ptr() as i32,
        iovs.len() as i32,
        rp0.as_mut_ptr() as i32,
    );
    match ret {
        0 => Ok(core::ptr::read(rp0.as_mut_ptr() as i32 as *const Size)),
        _ => Err(Errno(ret as u16)),
    }
}
pub unsafe fn proc_raise(sig: Signal) -> Result<(), Errno> {
    let ret = wasi_snapshot_preview1::proc_raise(sig.0 as i32);
    Ok(())
}
pub mod wasi_snapshot_preview1 {
    #[link(wasm_import_module = "wasi_snapshot_preview1")]
    extern "C" {
        pub fn fd_write(arg0: i32, arg1: i32, arg2: i32, arg3: i32) -> i32;
        pub fn proc_exit(arg0: i32) -> !;
        pub fn proc_raise(arg0: i32) -> i32;
    }
}
"#;

    #[test]
    fn each_pointer_and_size_is_as_wide_as_a_pointer() -> Result<(), String> {
        let made = widened(GENERATED, LIBC)?;
        assert!(made.contains("wasi_snapshot_preview1::fd_write(fd as i32, iovs.as_ptr() as usize, iovs.len() as usize, rp0.as_mut_ptr() as usize)"));
        assert!(made.contains("core::ptr::read(rp0.as_mut_ptr() as *const Size)"));
        assert!(
            made.contains(
                "pub fn fd_write(arg0: i32, arg1: usize, arg2: usize, arg3: usize) -> i32;"
            )
        );
        assert!(made.contains("pub fn proc_exit(arg0: i32) -> !;"));
        // An import wasi-libc does not declare, which passes no pointer, is left as it is.
        assert!(made.contains("wasi_snapshot_preview1::proc_raise(sig.0 as i32)"));
        assert!(made.contains("pub fn proc_raise(arg0: i32) -> i32;"));
        Ok(())
    }

    #[test]
    fn a_pointer_of_an_import_wasi_libc_does_not_declare_is_refused() {
        let pointed = GENERATED.replace(
            "proc_raise(sig.0 as i32)",
            "proc_raise(sig.as_ptr() as i32)",
        );
        assert!(
            widened(&pointed, LIBC)
                .is_err_and(|error| error.contains("`proc_raise` takes a pointer"))
        );
    }

    #[test]
    fn a_count_of_arguments_that_differs_is_refused() {
        let fewer = GENERATED.replace("        rp0.as_mut_ptr() as i32,\n", "");
        assert!(widened(&fewer, LIBC).is_err_and(|error| error.contains("with 3 arguments")));
    }

    #[test]
    fn an_argument_of_a_type_without_a_width_is_refused() {
        let unknown = LIBC.replace("int32_t arg0,", "uint8_t arg0,");
        assert!(widened(GENERATED, &unknown).is_err_and(|error| error.contains("`uint8_t arg0`")));
    }
}
