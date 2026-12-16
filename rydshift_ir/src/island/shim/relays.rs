//! Exports of a module whose source is another module's too. Every copy of the source declares
//! them, so none can carry its export name: each is a function the crate can reach, handed out
//! through the modules around it to the nearest whose source is its own, which exports it by name
//! with a call to it.

use std::cell::RefCell;

use super::super::classification::homes::Relay;
use super::super::manifest::Injection;

/// An exported function: what declares it, besides its body.
pub(super) struct Signature {
    pub export: String,
    pub visibility: &'static str,
    pub abi: &'static str,
    pub function: String,
    /// Each parameter as `name: type`.
    pub params: Vec<String>,
    /// ` -> type`, or nothing.
    pub output: String,
}

/// Where exports are declared.
enum Declared {
    /// In a module of their own, each by its export name.
    Named,
    /// In the module named, with no names, to be relayed.
    Copied(String),
    /// Among the items of a block in a function's body, each by its export name.
    Block,
}

/// How the exports of one module are declared, and those declared to be relayed.
pub struct Declaring {
    declared: Declared,
    relayed: RefCell<Vec<Signature>>,
}

impl Declaring {
    /// Exports each declared by its export name.
    pub fn named() -> Declaring {
        Declaring::of(Declared::Named)
    }

    /// Exports declared with no name in the module `module`, to be relayed.
    pub fn copied(module: String) -> Declaring {
        Declaring::of(Declared::Copied(module))
    }

    /// Exports declared among a block's items.
    pub fn block() -> Declaring {
        Declaring::of(Declared::Block)
    }

    fn of(declared: Declared) -> Declaring {
        Declaring {
            declared,
            relayed: RefCell::new(Vec::new()),
        }
    }

    /// What opens the module `named` that holds the exports, and what closes it. In a block that
    /// is an anonymous constant, whose own block sees the block's items, as a module would not.
    pub(super) fn opened(&self, named: &str) -> (String, &'static str) {
        match &self.declared {
            Declared::Named => (format!("mod {named} {{ "), "}"),
            Declared::Copied(module) => (format!("pub(crate) mod {module} {{ "), "}"),
            Declared::Block => ("const _: () = { ".to_owned(), "};"),
        }
    }

    /// What has the module of exports see the items around it.
    pub(super) fn glob(&self) -> &'static str {
        match self.declared {
            Declared::Named | Declared::Copied(_) => "use super::*; ",
            Declared::Block => "",
        }
    }

    /// How an item declared beside the exports is named from among them.
    pub(super) fn beside(&self) -> &'static str {
        match self.declared {
            Declared::Named | Declared::Copied(_) => "super::",
            Declared::Block => "",
        }
    }

    /// The function `signature` declares, with `body`.
    pub(super) fn function(&self, signature: Signature, body: &str) -> String {
        let Signature {
            export,
            visibility,
            abi,
            function,
            params,
            output,
        } = &signature;
        let params = params.join(", ");
        match self.declared {
            Declared::Named | Declared::Block => format!(
                "#[unsafe(export_name = \"{export}\")] {visibility}{abi}fn {function}({params}){output} {body}"
            ),
            Declared::Copied(_) => {
                let declared = format!("pub(crate) {abi}fn {function}({params}){output} {body}");
                self.relayed.borrow_mut().push(signature);
                declared
            }
        }
    }

    /// What hands the exports declared out through `relay` and names them, each module of it
    /// given its own by `group`, which no other relay of the crate has.
    pub fn relays(self, relay: &Relay, group: usize) -> Vec<Injection> {
        let (Declared::Copied(mut inner), relayed) = (self.declared, self.relayed.into_inner())
        else {
            return Vec::new();
        };
        let mut injections = Vec::new();
        let steps = relay.0.len();
        for (index, (place, child)) in relay.0.iter().enumerate() {
            let source = if index.saturating_add(1) < steps {
                let reach = format!("__rydshift_reach_{group}");
                let uses: String = relayed
                    .iter()
                    .map(|signature| {
                        format!(
                            "pub(crate) use super::{child}::{inner}::{}; ",
                            signature.function
                        )
                    })
                    .collect();
                let source = format!(" pub(crate) mod {reach} {{ {uses}}} ");
                inner = reach;
                source
            } else {
                let named: String = relayed
                    .iter()
                    .map(|signature| named(signature, &format!("super::{child}::{inner}")))
                    .collect();
                format!(" mod __rydshift_relays_{group} {{ {named}}} ")
            };
            injections.push(Injection {
                file: place.file.clone(),
                position: place.position,
                source,
            });
        }
        injections
    }
}

/// The export `signature` declares by its name, which calls the function at `path`.
fn named(signature: &Signature, path: &str) -> String {
    let Signature {
        export,
        visibility,
        abi,
        function,
        params,
        output,
    } = signature;
    let arguments: Vec<&str> = params
        .iter()
        .map(|param| param.split(':').next().unwrap_or_default().trim())
        .collect();
    format!(
        "#[unsafe(export_name = \"{export}\")] {visibility}{abi}fn {function}({params}){output} {{ {path}::{function}({arguments}) }} ",
        params = params.join(", "),
        arguments = arguments.join(", "),
    )
}
