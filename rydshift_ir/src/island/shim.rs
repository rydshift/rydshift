//! The Rust an island is compiled with that the crate does not have: an export for each
//! island function, the codec of each struct and enum that crosses, and what those stand on.

use std::collections::BTreeSet;
use std::path::Path;

use rydshift_island::source;

use super::classification::crossing::{Access, Borrowed, Crossing, Given, Lend};
use super::classification::homes::{Home, Safety};
use super::classification::proxies::Proxies;
use super::manifest::SourceFile;
use crate::adt::Pointer;
use crate::island::home::{DirectParam, Scalar};
use giving::give;
use taking::take;

pub use rydshift_island::source::LONGEST_TUPLE;

/// The module the support source is written into, at the root of the crate.
const SUPPORT_MODULE: &str = "__rydshift_support";
/// The module the island's half of the byte codec is written into, at the root of the crate.
pub const WIRE_MODULE: &str = "__rydshift_wire";
/// The module the support's exports are written into, at the root of the crate.
const ENTRIES_MODULE: &str = "__rydshift_entries";
/// The module of what is written into a module. It is a child of the module whose items it
/// names, so it can name them whatever their visibility.
const EXPORTS_MODULE: &str = "__rydshift_exports";
/// The module of the codecs written into a module, a child of it as the exports are, which
/// names the module's types as `super::`.
const CODECS_MODULE: &str = "__rydshift_codecs";

/// What the exports stand on, as a module of the crate.
/// The features of the standard library every crate an island is compiled from turns on, for
/// what is written into it.
pub const ISLAND_FEATURES: [&str; 9] = source::FEATURES;

/// The features the proxies of a generic export take: a proxy of a function trait implements it
/// as any trait is implemented.
pub const PROXY_FEATURES: [&str; 2] = ["fn_traits", "unboxed_closures"];

pub fn support_module() -> String {
    format!(
        "mod {SUPPORT_MODULE} {{\n{}\n#[cfg(target_family = \"wasm\")]\nmod wide_atomics {{\n{}}}\n}}",
        source::SUPPORT,
        source::WIDE_ATOMICS
    )
}

/// The island's half of the byte codec, as a module of the crate whose files are not on disk.
pub fn wire_module() -> String {
    // Public, since a crate whose codec writes a linked crate's type that only that crate can
    // build writes it through that crate's codec.
    format!("#[doc(hidden)] pub mod {WIRE_MODULE};")
}

/// The files of the codec's module, where the module tree of a crate whose root module is the
/// file `root` looks for them: beside that file, as for any module the root declares.
/// `tuples` are the lengths of the longer tuples the crate's values hold.
pub fn wire_files(root: &Path, tuples: &BTreeSet<usize>) -> Vec<SourceFile> {
    source::WIRE
        .iter()
        .map(|(name, text)| {
            let mut source = (*text).to_owned();
            if *name == source::TUPLES {
                source.extend(tuples.iter().copied().map(source::tuple_codec));
            }
            SourceFile {
                path: root.with_file_name(WIRE_MODULE).join(name),
                source,
            }
        })
        .collect()
}

/// An island function as its export is written.
pub struct Exported<'island> {
    /// The name of the export.
    pub export: &'island str,
    /// The name of the function that is exported, which is unique in its module.
    pub function: String,
    pub crossing: &'island Crossing,
    pub home: &'island Home,
    /// The host proxy of each of the function's slots, where it is generic.
    pub proxies: &'island Proxies,
}

/// A type whose values stay in the island, and the export that drops one the host lets go.
pub struct Released<'island> {
    pub export: &'island str,
    /// The name of the function that is exported, which is unique in its module.
    pub function: String,
    /// The type as its module names it.
    pub name: &'island str,
    /// How many lifetimes the type is generic over.
    pub lifetimes: usize,
    /// The export that copies a value of the type, which is `Copy`.
    pub copied: Option<Copied<'island>>,
    /// How a pointer reaches a value of the type: the host hands back the metadata of a wide
    /// one beside the address.
    pub pointer: Pointer,
}

/// The export that copies a value of a type that is `Copy` into a box of its own.
pub struct Copied<'island> {
    pub export: &'island str,
    /// The name of the function that is exported, which is unique in its module.
    pub function: String,
}

/// The call of the function with `arguments`, from the module of its exports.
fn call(home: &Home, arguments: &[String]) -> String {
    let call = format!("{}({})", home.function, arguments.join(", "));
    match home.safety {
        Safety::Safe => call,
        Safety::Unsafe => format!("unsafe {{ {call} }}"),
    }
}

/// A parameter of a direct export as the export declares it, and the statement that makes
/// what the function is handed of it, where that is more than the parameter.
fn direct_param(index: usize, param: DirectParam) -> (String, Option<String>) {
    let argument = format!("argument{index}");
    let (start, length) = (format!("{argument}_start"), format!("{argument}_length"));
    // A host may hand no place for no elements, and `from_raw_parts` takes only a real one.
    let borrowed = |pointer: &str, borrow: &str, made: String| {
        (
            format!("{start}: {pointer}, {length}: usize"),
            Some(format!(
                "let {argument}: {borrow} = if {length} == 0 {{ crate::__rydshift_extern_core::default::Default::default() }} else {{ {made} }}; "
            )),
        )
    };
    let elements = |function: &str, kept: &str| {
        format!(
            "/* SAFETY: the host hands where {length} elements it holds start, each a value of its type laid out as Rust lays it out, and {kept} until the call returns. */ unsafe {{ crate::__rydshift_extern_core::slice::{function}({start}, {length}) }}"
        )
    };
    match param {
        DirectParam::Scalar(scalar) => (format!("{argument}: {}", scalar.rust_name()), None),
        DirectParam::Slice(scalar) => {
            let element = scalar.rust_name();
            borrowed(
                &format!("*const {element}"),
                &format!("&[{element}]"),
                elements("from_raw_parts", "changes none of them"),
            )
        }
        DirectParam::SliceMut(scalar) => {
            let element = scalar.rust_name();
            borrowed(
                &format!("*mut {element}"),
                &format!("&mut [{element}]"),
                elements("from_raw_parts_mut", "reaches none of them otherwise"),
            )
        }
        DirectParam::Text => borrowed(
            "*const u8",
            "&str",
            format!(
                "/* SAFETY: the host hands where the {length} bytes of its text start, which are UTF-8 as its text is by construction, and changes none of them until the call returns. */ unsafe {{ crate::__rydshift_extern_core::str::from_utf8_unchecked(crate::__rydshift_extern_core::slice::from_raw_parts({start}, {length})) }}"
            ),
        ),
    }
}

/// The export of a function whose values each cross as themselves, a slice as where its
/// elements are and how many.
fn direct_export(
    exported: &Exported<'_>,
    params: &[DirectParam],
    output: Option<Scalar>,
) -> String {
    let mut declared = Vec::new();
    let mut made = String::new();
    for (index, param) in params.iter().enumerate() {
        let (declaration, making) = direct_param(index, *param);
        declared.push(declaration);
        made.push_str(&making.unwrap_or_default());
    }
    let arguments: Vec<String> = (0..params.len())
        .map(|index| format!("argument{index}"))
        .collect();
    let output = output.map_or_else(String::new, |scalar| format!(" -> {}", scalar.rust_name()));
    let call = call(exported.home, &arguments);
    // A value the function takes back may borrow what its call keeps, as long as it lives.
    let body =
        format!("{{ let _kept = crate::{WIRE_MODULE}::kept::Frame::enter(); {made}{call} }}");
    format!(
        "#[unsafe(export_name = \"{export}\")] pub extern \"C\" fn {function}({declared}){output} {{ crate::{SUPPORT_MODULE}::guarded(|| {body}) }}",
        export = exported.export,
        function = exported.function,
        declared = declared.join(", "),
    )
}

/// The export of a function whose values cross as bytes: it reads each argument into a
/// value it holds, hands the function those or lends them, and writes what the function
/// gives back, after whatever the function was lent to change.
fn bytes_export(exported: &Exported<'_>, params: &[Lend], output: &Given) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let mut held = String::new();
    let mut arguments = Vec::new();
    let mut changed = String::new();
    let mut forgotten = String::new();
    for (index, lend) in params.iter().enumerate() {
        // The type of what is read is the function's to say: the export names none, but
        // that of a handle, which is an address whatever the value is.
        let (mutable, ty) = match lend {
            Lend::Changed | Lend::ChangedParts(_) => ("mut ", String::new()),
            Lend::Handle(Access::Moved) => ("", format!(": {wire}::handle::Address")),
            Lend::Handle(Access::Copied | Access::Shared | Access::Mutable)
            | Lend::Storing(_)
            | Lend::HandleReferenced(_) => ("", format!(": {wire}::handle::Placed<_>")),
            Lend::Elements(_) => ("", format!(": {wire}::handle::Elements")),
            Lend::Formatter => ("", format!(": {wire}::format::Spec")),
            Lend::Proxy { .. } => ("", ": u64".to_owned()),
            Lend::Owned
            | Lend::Taken(_)
            | Lend::Lent
            | Lend::Referenced
            | Lend::LentElements
            | Lend::Kept => ("", String::new()),
        };
        // What is lent for the call alone is read as such: an error the island keeps stays
        // where the host holds it.
        let read = match lend {
            Lend::Lent | Lend::Referenced | Lend::LentElements => {
                format!("{wire}::io::lending(|| {wire}::Decode::decode(&mut input))?")
            }
            Lend::Taken(taken) | Lend::ChangedParts(taken) => take(taken, "&mut input", 0),
            Lend::Owned
            | Lend::Kept
            | Lend::Changed
            | Lend::Handle(_)
            | Lend::Storing(_)
            | Lend::HandleReferenced(_)
            | Lend::Elements(_)
            | Lend::Formatter
            | Lend::Proxy { .. } => format!("{wire}::Decode::decode(&mut input)?"),
        };
        held.push_str(&format!("let {mutable}held{index}{ty} = {read}; "));
        // What a value the island keeps may borrow is kept by each value the call gives.
        if *lend == Lend::Kept {
            held.push_str(&format!(
                "let lent{index} = {wire}::lend::Lent::lend(unsafe {{ {wire}::kept::keep_shared(held{index}) }})?; "
            ));
        }
        // What is lent is lent before the call, which it may not be: a field held as another
        // type than its own is a fault of the codec.
        if *lend == Lend::Lent {
            held.push_str(&format!(
                "let lent{index} = {wire}::lend::Lent::lend(&held{index})?; "
            ));
        }
        // What a reference refers to, or each element of a slice that borrows, may hold what is
        // owned, moved out of what was read: it is let go of after the call without the
        // program's destructors, as what was read is.
        let lending = match lend {
            Lend::Referenced => Some(format!("{wire}::lend::Lent::lend")),
            Lend::LentElements => Some(format!("{wire}::elements::LentElements::lend")),
            Lend::Owned
            | Lend::Taken(_)
            | Lend::Lent
            | Lend::Kept
            | Lend::Changed
            | Lend::ChangedParts(_)
            | Lend::Handle(_)
            | Lend::Storing(_)
            | Lend::HandleReferenced(_)
            | Lend::Elements(_)
            | Lend::Formatter
            | Lend::Proxy { .. } => None,
        };
        if let Some(lending) = lending {
            held.push_str(&format!(
                "let lent{index} = crate::__rydshift_extern_core::mem::ManuallyDrop::new({lending}(&held{index})?); "
            ));
            forgotten.push_str(&format!(
                "{wire}::Forget::forget(crate::__rydshift_extern_core::mem::ManuallyDrop::into_inner(lent{index})); "
            ));
        }
        // What a formatter is lent writes into text the export holds, and gives back.
        if *lend == Lend::Formatter {
            held.push_str(&format!(
                "let mut written{index} = crate::__rydshift_extern_std::string::String::new(); let mut formatter{index} = held{index}.formatter(&mut written{index}); "
            ));
        }
        let handed =
            |function: &str| format!("unsafe {{ {wire}::handle::{function}(held{index}) }}");
        arguments.push(match lend {
            Lend::Owned | Lend::Taken(_) => format!("held{index}"),
            Lend::Lent | Lend::Kept => format!("lent{index}"),
            Lend::Referenced => format!("&*lent{index}"),
            Lend::LentElements => format!("&**lent{index}"),
            Lend::Changed => format!("{wire}::lend::LentMut::lend(&mut held{index})"),
            Lend::ChangedParts(_) => format!("&mut held{index}"),
            Lend::Handle(Access::Moved) => handed("take"),
            // A copy is read out of the box, which the host keeps.
            Lend::Handle(Access::Copied) => format!("*{}", handed("borrow_placed")),
            Lend::Handle(Access::Shared) => handed("borrow_placed"),
            Lend::Handle(Access::Mutable) => handed("borrow_placed_mut"),
            Lend::Storing(Borrowed::Shared) => handed("borrow_storing"),
            Lend::Storing(Borrowed::Mutable) => handed("borrow_storing_mut"),
            Lend::HandleReferenced(through) => format!(
                "{}{}",
                (0..*through).map(|_| '&').collect::<String>(),
                handed("borrow_placed")
            ),
            Lend::Elements(Borrowed::Shared) => handed("borrow_elements"),
            Lend::Elements(Borrowed::Mutable) => handed("borrow_elements_mut"),
            Lend::Formatter => format!("&mut formatter{index}"),
            Lend::Proxy { slot, access } => {
                proxies::proxy_argument(exported.proxies, *slot, *access, &format!("held{index}"))
            }
        });
        match lend {
            Lend::Changed => {
                changed.push_str(&format!("{wire}::Give::give(held{index}, output)?; "));
            }
            Lend::ChangedParts(taken) => changed.push_str(&give(
                &taken.given_back(),
                &format!("held{index}"),
                "output",
                0,
            )),
            // What was written is text: the buffer it was written into is the island's own.
            Lend::Formatter => {
                changed.push_str(&format!(
                    "{wire}::Encode::encode(written{index}.as_str(), output)?; "
                ));
            }
            Lend::Owned
            | Lend::Taken(_)
            | Lend::Lent
            | Lend::Referenced
            | Lend::LentElements
            | Lend::Kept
            | Lend::Handle(_)
            | Lend::Storing(_)
            | Lend::HandleReferenced(_)
            | Lend::Elements(_)
            | Lend::Proxy { .. } => {}
        }
    }
    let call = call(exported.home, &arguments);
    let run = if changed.is_empty() {
        format!(
            "let answer = {call}; {}",
            give(output, "answer", "output", 0)
        )
    } else {
        // What the function changed is written first, and whether or not the function
        // returned: a panic leaves it changed too. The answer may borrow from what was
        // lent, so it is written out inside the call, before that is read again.
        format!(
            "let outcome = crate::__rydshift_extern_std::panic::catch_unwind(crate::__rydshift_extern_std::panic::AssertUnwindSafe(|| -> crate::__rydshift_extern_core::result::Result<crate::__rydshift_extern_std::vec::Vec<u8>, {wire}::TooLong> {{ let answer = {call}; let mut written = crate::__rydshift_extern_std::vec::Vec::new(); {}crate::__rydshift_extern_core::result::Result::Ok(written) }})); {changed}match outcome {{ crate::__rydshift_extern_core::result::Result::Ok(written) => output.extend(written?), crate::__rydshift_extern_core::result::Result::Err(panic) => crate::__rydshift_extern_std::panic::resume_unwind(panic) }} ",
            give(output, "answer", "&mut written", 0)
        )
    };
    // The proxies are a module of their own, which the code of another export names, and so
    // does the module of island values the exports may be written in.
    let (items, used) = if exported.proxies.is_empty() {
        (String::new(), String::new())
    } else {
        let module = proxies::proxies_module(&exported.function);
        (
            format!(
                "pub(crate) mod {module} {{ use super::*; {} }} ",
                proxies::proxy_items(exported.proxies)
            ),
            format!("use self::{module}::*; "),
        )
    };
    format!(
        "{items}#[unsafe(export_name = \"{export}\")] pub extern \"C\" fn {function}() {{ {used}crate::{SUPPORT_MODULE}::answered(|input, output| {{ let _kept = {wire}::kept::Frame::enter(); let mut input = {wire}::Input::new(input); {types}{held}input.finish()?; {run}{forgotten}crate::__rydshift_extern_core::result::Result::<(), {wire}::Fault>::Ok(()) }}) }}",
        export = exported.export,
        function = exported.function,
        types = proxies::types_read(exported.proxies),
    )
}

/// The export that drops a value of the type `released` names, which the host held by a
/// handle and lets go. A destructor that panics unwinds inside the island, like any.
fn release_export(released: &Released<'_>) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    // A lifetime is elided, not left out: a crate may deny paths that hide one.
    let lifetimes = if released.lifetimes == 0 {
        String::new()
    } else {
        format!("<{}>", vec!["'_"; released.lifetimes].join(", "))
    };
    let (params, placed) = match released.pointer {
        Pointer::Thin => (
            "address: usize",
            format!("{wire}::handle::Placed::at({wire}::handle::Address(address))"),
        ),
        Pointer::Wide => (
            "address: usize, extent: usize",
            format!("{wire}::handle::Placed::of_words(address, extent)"),
        ),
    };
    let release = format!(
        "#[unsafe(export_name = \"{export}\")] pub extern \"C\" fn {function}({params}) {{ crate::{SUPPORT_MODULE}::guarded(|| unsafe {{ {wire}::handle::release_placed::<super::{name}{lifetimes}>({placed}) }}) }}",
        export = released.export,
        function = released.function,
        name = released.name,
    );
    let Some(copied) = &released.copied else {
        return release;
    };
    // A copy is the value's bytes in a box of their own; making one runs nothing that panics.
    // It keeps what the value it copies keeps.
    format!(
        "{release} #[unsafe(export_name = \"{export}\")] pub extern \"C\" fn {function}(address: usize) -> usize {{ crate::{SUPPORT_MODULE}::guarded(|| {{ let _kept = {wire}::kept::Frame::enter(); unsafe {{ {wire}::handle::give(*{wire}::handle::borrow::<super::{name}{lifetimes}>({wire}::handle::Address(address))) }}.0 }}) }}",
        export = copied.export,
        function = copied.function,
        name = released.name,
    )
}

/// What is written into one module for its island functions and its types that stay in the
/// island: the exports of those functions, and the exports that drop values of those types. It
/// is one line, so that it can be written before the module's closing brace without moving
/// anything to another line.
pub fn exports_module(functions: &[Exported<'_>], released: &[Released<'_>]) -> String {
    // An impl names its type and its trait as its module does, and so does the export of a
    // method of it: everything the module can name is named here the same way.
    let mut source = format!("mod {EXPORTS_MODULE} {{ use super::*; ");
    for exported in functions {
        source.push_str(&match exported.crossing {
            Crossing::Direct { params, output } => direct_export(exported, params, *output),
            Crossing::Bytes { params, output } => bytes_export(exported, params, output),
        });
        source.push(' ');
    }
    for type_released in released {
        source.push_str(&release_export(type_released));
        source.push(' ');
    }
    source.push('}');
    source
}

mod bridged;
mod codecs;
mod entries;
mod giving;
mod lent;
mod payloads;
mod proxies;
mod records;
pub mod rooted;
mod taking;
pub mod values;

pub use proxies::{proxies_path, slot_types};
#[cfg(test)]
mod tests;

pub use codecs::{codecs_module, record_injections};
pub use entries::{entries_module, entry_exports};
pub use payloads::{payload_module, payloads_module};
