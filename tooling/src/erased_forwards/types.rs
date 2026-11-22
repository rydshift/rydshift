//! A Swift type as a requirement's declaration writes it, and what makes a value of it one of the
//! same type written with other leaves: each leaf by Swift's cast, which holds a value of the
//! other's, or by the leaf a conversion is made with, and a type that holds one made again around
//! what it holds made so.

/// A Swift type: a name, dotted, and what it is generic at, a tuple, or a function.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) enum Ty {
    Named(String, Vec<Ty>),
    Tuple(Vec<Ty>),
    Function {
        params: Vec<Ty>,
        throws: bool,
        output: Box<Ty>,
    },
}

/// The runtime's iterators of one item that make one of other items of themselves, their state
/// kept, by `crossed`: each of its items made the other's, and back where it is handed back.
const CROSSED_ONE: [&str; 14] = [
    "StepByIter",
    "ChainIter",
    "FilterIter",
    "FuseIter",
    "InspectIter",
    "Peekable",
    "SkipWhileIter",
    "TakeWhileIter",
    "SkipIter",
    "TakeIter",
    "RevIter",
    "EnumerateIter",
    "ClonedIter",
    "CopiedIter",
];

/// The runtime's iterators generic at two types that are made of other types so: what an adapter
/// steps and what it gives, or the items of two iterators.
const CROSSED_TWO: [&str; 3] = ["MapIter", "FilterMapIter", "ZipIter"];

/// A reader of a type's text.
struct Reader<'text> {
    text: &'text str,
    at: usize,
}

impl Reader<'_> {
    fn rest(&self) -> &str {
        self.text.get(self.at..).unwrap_or_default()
    }

    fn skip_spaces(&mut self) {
        let skipped = self
            .rest()
            .len()
            .saturating_sub(self.rest().trim_start().len());
        self.at = self.at.saturating_add(skipped);
    }

    /// Whether the text goes on with `word`, which is then read.
    fn eat(&mut self, word: &str) -> bool {
        self.skip_spaces();
        if self.rest().starts_with(word) {
            self.at = self.at.saturating_add(word.len());
            return true;
        }
        false
    }

    /// Each type of a list up to `close`, separated by commas.
    fn list(&mut self, close: &str) -> Result<Vec<Ty>, String> {
        let mut parts = Vec::new();
        if self.eat(close) {
            return Ok(parts);
        }
        loop {
            parts.push(self.ty()?);
            if self.eat(close) {
                return Ok(parts);
            }
            if !self.eat(",") {
                return Err(format!("a list that does not close in `{}`", self.text));
            }
        }
    }

    fn ty(&mut self) -> Result<Ty, String> {
        for attribute in ["@escaping ", "inout "] {
            self.eat(attribute);
        }
        let mut read = if self.eat("(") {
            let parts = self.list(")")?;
            let throws = self.eat("throws(Panic)");
            if self.eat("->") {
                Ty::Function {
                    params: parts,
                    throws,
                    output: Box::new(self.ty()?),
                }
            } else {
                match <[Ty; 1]>::try_from(parts) {
                    Ok([only]) => only,
                    Err(parts) => Ty::Tuple(parts),
                }
            }
        } else {
            self.skip_spaces();
            let name: String = self
                .rest()
                .chars()
                .take_while(|character| {
                    character.is_ascii_alphanumeric() || *character == '_' || *character == '.'
                })
                .collect();
            if name.is_empty() {
                return Err(format!("no type at `{}` in `{}`", self.rest(), self.text));
            }
            self.at = self.at.saturating_add(name.len());
            let arguments = if self.rest().starts_with('<') {
                self.at = self.at.saturating_add(1);
                self.list(">")?
            } else {
                Vec::new()
            };
            Ty::Named(name, arguments)
        };
        while self.rest().starts_with('?') {
            self.at = self.at.saturating_add(1);
            read = Ty::Named("Swift.Optional".to_owned(), vec![read]);
        }
        Ok(read)
    }
}

impl Ty {
    /// The type `text` writes.
    pub(super) fn parse(text: &str) -> Result<Ty, String> {
        let mut reader = Reader { text, at: 0 };
        let read = reader.ty()?;
        reader.skip_spaces();
        if !reader.rest().is_empty() {
            return Err(format!("text after the type `{text}`"));
        }
        Ok(read)
    }

    /// The type as Swift writes it.
    pub(super) fn text(&self) -> String {
        let joined = |parts: &[Ty]| parts.iter().map(Ty::text).collect::<Vec<_>>().join(", ");
        match self {
            Ty::Named(name, arguments) if arguments.is_empty() => name.clone(),
            Ty::Named(name, arguments) => format!("{name}<{}>", joined(arguments)),
            Ty::Tuple(parts) => format!("({})", joined(parts)),
            Ty::Function {
                params,
                throws,
                output,
            } => {
                let effects = if *throws { " throws(Panic)" } else { "" };
                format!("({}){effects} -> {}", joined(params), output.text())
            }
        }
    }

    /// The type, each leaf that `renamed` names another that other.
    pub(super) fn renamed(&self, renamed: &dyn Fn(&str) -> Option<String>) -> Ty {
        let each = |parts: &[Ty]| parts.iter().map(|part| part.renamed(renamed)).collect();
        match self {
            Ty::Named(name, arguments) if arguments.is_empty() => {
                Ty::Named(renamed(name).unwrap_or_else(|| name.clone()), Vec::new())
            }
            Ty::Named(name, arguments) => Ty::Named(name.clone(), each(arguments)),
            Ty::Tuple(parts) => Ty::Tuple(each(parts)),
            Ty::Function {
                params,
                throws,
                output,
            } => Ty::Function {
                params: each(params),
                throws: *throws,
                output: Box::new(output.renamed(renamed)),
            },
        }
    }
}

/// What makes `value`, of the leaf `from`, one of the leaf `to`.
pub(super) type Leaf = fn(&str, &Ty, &Ty) -> String;

/// A leaf made by Swift's cast, which holds a value of the other's.
fn cast_leaf(value: &str, _: &Ty, to: &Ty) -> String {
    format!("({value} as! {})", to.text())
}

/// What a conversion is made with: what names each value it binds, and what makes each leaf.
pub(super) struct Fresh {
    count: usize,
    leaf: Leaf,
}

impl Fresh {
    pub(super) fn new() -> Fresh {
        Fresh::leaves(cast_leaf)
    }

    /// A conversion each leaf of which `leaf` makes.
    pub(super) fn leaves(leaf: Leaf) -> Fresh {
        Fresh { count: 0, leaf }
    }

    /// What `body` makes, each leaf made by `leaf` instead.
    pub(super) fn with_leaf<T>(&mut self, leaf: Leaf, body: impl FnOnce(&mut Fresh) -> T) -> T {
        let outer = std::mem::replace(&mut self.leaf, leaf);
        let made = body(self);
        self.leaf = outer;
        made
    }

    pub(super) fn name(&mut self, stem: &str) -> String {
        let name = format!("{stem}{}", self.count);
        self.count = self.count.saturating_add(1);
        name
    }
}

/// The closure that makes a value of `from` one of `to`.
pub(super) fn closure(from: &Ty, to: &Ty, fresh: &mut Fresh) -> Result<String, String> {
    let part = fresh.name("part");
    let made = converted(&part, from, to, fresh)?;
    // A function the closure is handed is called by the one it makes, which outlives the call.
    let escaping = match from {
        Ty::Function { .. } => "@escaping ",
        Ty::Named(..) | Ty::Tuple(_) => "",
    };
    Ok(format!(
        "{{ ({part}: {escaping}{}) in {made} }}",
        from.text()
    ))
}

/// `value`, of `from`, as `to`, the same type written with other leaves, which Swift's cast makes
/// one of the other.
pub(super) fn converted(
    value: &str,
    from: &Ty,
    to: &Ty,
    fresh: &mut Fresh,
) -> Result<String, String> {
    if from == to {
        return Ok(value.to_owned());
    }
    let fail = || format!("no making of `{}` as `{}`", from.text(), to.text());
    match (from, to) {
        (Ty::Named(_, from_arguments), Ty::Named(_, to_arguments))
            if from_arguments.is_empty() && to_arguments.is_empty() =>
        {
            Ok((fresh.leaf)(value, from, to))
        }
        (Ty::Named(from_name, froms), Ty::Named(to_name, tos))
            if from_name == to_name && froms.len() == tos.len() =>
        {
            held(value, from_name, froms, tos, fresh).ok_or_else(fail)?
        }
        (Ty::Tuple(froms), Ty::Tuple(tos)) if froms.len() == tos.len() => {
            let whole = fresh.name("whole");
            let mut parts = Vec::new();
            for (index, (from, to)) in froms.iter().zip(tos).enumerate() {
                parts.push(converted(&format!("{whole}.{index}"), from, to, fresh)?);
            }
            Ok(format!(
                "{{ ({whole}: {}) in ({}) }}({value})",
                from.text(),
                parts.join(", ")
            ))
        }
        (
            Ty::Function {
                params: froms,
                throws: from_throws,
                output: from_output,
            },
            Ty::Function {
                params: tos,
                throws: to_throws,
                output: to_output,
            },
        ) if froms.len() == tos.len() && from_throws == to_throws => {
            let called = called(value, froms, tos, *from_throws, fresh)?;
            let effects = if *to_throws { " throws(Panic)" } else { "" };
            Ok(format!(
                "{{ ({}){effects} -> {} in {} }}",
                called.params.join(", "),
                to_output.text(),
                converted(&called.call, from_output, to_output, fresh)?
            ))
        }
        (Ty::Named(..) | Ty::Tuple(_) | Ty::Function { .. }, _) => Err(fail()),
    }
}

/// A call of a function through the parameters of another: each parameter, and the call handed
/// each made the function's.
struct Called {
    params: Vec<String>,
    call: String,
}

/// `function`, of parameters `froms`, called with what a function of `tos` is handed made back.
fn called(
    function: &str,
    froms: &[Ty],
    tos: &[Ty],
    throws: bool,
    fresh: &mut Fresh,
) -> Result<Called, String> {
    let mut params = Vec::new();
    let mut arguments = Vec::new();
    for (from, to) in froms.iter().zip(tos) {
        let name = fresh.name("handed");
        arguments.push(converted(&name, to, from, fresh)?);
        params.push(format!("{name}: {}", to.text()));
    }
    let tried = if throws { "try " } else { "" };
    Ok(Called {
        params,
        call: format!("({tried}{function}({}))", arguments.join(", ")),
    })
}

/// `value`, of `name` generic at `froms`, as one of it generic at `tos`: none where the runtime
/// makes none of it.
fn held(
    value: &str,
    name: &str,
    froms: &[Ty],
    tos: &[Ty],
    fresh: &mut Fresh,
) -> Option<Result<String, String>> {
    let closures = |pairs: &[(&Ty, &Ty)], fresh: &mut Fresh| -> Result<String, String> {
        let mut made = Vec::new();
        for (from, to) in pairs {
            made.push(closure(from, to, fresh)?);
            made.push(closure(to, from, fresh)?);
        }
        Ok(made.join(", "))
    };
    let pairs: Vec<(&Ty, &Ty)> = froms.iter().zip(tos).collect();
    Some(match (name, froms, tos) {
        // Swift's compiler crashes lowering an optional's `map` of a function, so it is unwrapped.
        ("Swift.Optional", [from @ Ty::Function { .. }], [to]) => {
            let held = fresh.name("held");
            converted(&held, from, to, fresh).map(|made| {
                format!(
                    "{{ () -> Swift.Optional<{}> in guard let {held} = {value} else {{ return nil }}; return {made} }}()",
                    to.text()
                )
            })
        }
        ("Swift.Optional" | "Swift.Array", [from], [to]) => {
            closure(from, to, fresh).map(|made| format!("{value}.map {made}"))
        }
        ("ArraySlice", [from], [to]) => {
            closure(from, to, fresh).map(|made| format!("ArraySlice({value}.map {made})"))
        }
        ("RustResult", [from_ok, from_err], [to_ok, to_err]) => {
            let mut made = value.to_owned();
            if from_ok != to_ok {
                match closure(from_ok, to_ok, fresh) {
                    Ok(each) => made = format!("{made}.map {each}"),
                    Err(error) => return Some(Err(error)),
                }
            }
            if from_err != to_err {
                match closure(from_err, to_err, fresh) {
                    Ok(each) => made = format!("{made}.mapErr {each}"),
                    Err(error) => return Some(Err(error)),
                }
            }
            Ok(made)
        }
        ("Flow", [from, stop], [to, same]) if stop == same => {
            closure(from, to, fresh).map(|made| format!("{value}.mapProceed {made}"))
        }
        ("Owning", _, _) => owning(value, froms, tos, fresh),
        // A place is the same place read as the other type, and written made back.
        ("MutRef", [_], [_]) => {
            closures(&pairs, fresh).map(|made| format!("{value}.crossed({made})"))
        }
        ("Iter", [_], [_]) => {
            closures(&pairs, fresh).map(|made| format!("{value}.crossedItems({made})"))
        }
        (one, [_], [_]) if CROSSED_ONE.contains(&one) => {
            closures(&pairs, fresh).map(|made| format!("{value}.crossed({made})"))
        }
        (two, [_, _], [_, _]) if CROSSED_TWO.contains(&two) => {
            closures(&pairs, fresh).map(|made| format!("{value}.crossed({made})"))
        }
        _ => return None,
    })
}

/// `value`, an `Owning` generic at `froms`, its last what it gives, as one generic at `tos`: one
/// that calls it with what it is handed made back and gives what it gives made, dropped, cloned
/// and copied as it is.
fn owning(value: &str, froms: &[Ty], tos: &[Ty], fresh: &mut Fresh) -> Result<String, String> {
    let (Some((from_output, from_params)), Some((to_output, to_params))) =
        (froms.split_last(), tos.split_last())
    else {
        return Err("an `Owning` that gives nothing".to_owned());
    };
    let held = fresh.name("owning");
    let called = called(&format!("{held}.call"), from_params, to_params, true, fresh)?;
    let from = Ty::Named("Owning".to_owned(), froms.to_vec());
    Ok(format!(
        "{value}.adapted {{ ({held}: {}) in {{ ({}) throws(Panic) -> {} in {} }} }}",
        from.text(),
        called.params.join(", "),
        to_output.text(),
        converted(&called.call, from_output, to_output, fresh)?
    ))
}
