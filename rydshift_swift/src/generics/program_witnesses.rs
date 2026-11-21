//! The witness generic code that takes a value of the program's as a function is handed for each
//! other bound of it: the value's own impl, read through what holds it as the function, by the
//! runtime's forwarder of a trait of the standard library's or the module's of a trait of the
//! crate's (`items/traits/forwarder.rs`).

use std::cell::Cell;

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::programs::ProgramCallable;
use crate::SwiftCodegen;
use crate::items::traits::forwarder::Sides;
use crate::paths;
use crate::runtime::{Arithmetic, ProgramName, Runtime};
use crate::swift::{
    Declaration, Expression as SwiftExpression, Function as SwiftFunction, Param, Statement,
    Type as SwiftType,
};
use crate::witnesses::Witnessed;

/// What a maker of the function of a new value of a type of the program's is keyed by: the
/// type, what holds it, and the witnesses of its function trait and its `Clone`.
pub(crate) type MakerKey = (SwiftType, SwiftType, Option<SwiftType>, Option<SwiftType>);

/// The name of the module's maker it declared `index`th.
fn maker_name(index: usize) -> String {
    format!("ProgramMade{index}")
}

impl SwiftCodegen<'_> {
    /// The witness generic code that takes `program` as a function is handed for its bound by
    /// `proof`'s trait, another trait of the program's type: the value's own, read through the
    /// function, and a clone of the function the function of a clone of the value.
    pub(crate) fn program_witness(
        &self,
        program: &ProgramCallable,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let owning = self.program_owning_type(program, span)?;
        // A parameter bound by a trait beside the function traits and the markers is an `Owning`.
        if !matches!(owning, SwiftType::Named { .. }) {
            self.error_at(
                Some(span),
                "rydshift: a bound of a value of the program's held as a plain function",
            );
            return None;
        }
        if !self.forwards_as_is(program, proof) {
            return self.unsupported(
                Some(span),
                "a trait of a value of the program's that generic code takes as a function, whose arguments or associated types name the value's type",
            );
        }
        let own = self.witness_type(proof, span)?;
        // An `Ord` whose impl leaves `max`, `min` and `clamp` to the trait chooses by `cmp`.
        if proof.trait_ref.trait_id == TraitId::Std(StdTrait::Ord) && !self.writes_own_choice(proof)
        {
            return Some(Runtime::Program(ProgramName::Ord).ty(vec![own, owning]));
        }
        let maker = || self.program_maker(program, span);
        let sides = Sides {
            rhs: proof.trait_ref.arguments.first() == Some(&program.program),
            output: self
                .impl_associated(proof, StdAssociatedType::Output)
                .is_some_and(|output| *output == program.program),
        };
        match self.held_bound(proof.trait_ref.trait_id, own, owning, &maker, sides, span) {
            Some(witness) => Some(witness),
            None => self.unsupported(
                Some(span),
                "this trait of a value of the program's that generic code takes as a function",
            ),
        }
    }

    /// The module's maker of the function of a new value of `program`'s type, as generic code
    /// that makes one through a bound holds it, declared the first time it is asked for. None
    /// where the type or the function names a parameter of the code that hands it, which no
    /// declaration of the module can name.
    fn program_maker(&self, program: &ProgramCallable, span: SpanId) -> Option<SwiftType> {
        let mut parameters = Vec::new();
        program.program.collect_parameters(&mut parameters);
        for ty in program.erased.params.iter().chain([&program.erased.output]) {
            ty.collect_parameters(&mut parameters);
        }
        if !parameters.is_empty() {
            return None;
        }
        let program_type = self.swift_type(&program.program, Some(span))?;
        let owning = self.program_owning_type(program, span)?;
        let key = (
            program_type.clone(),
            owning.clone(),
            program.called.clone(),
            program.cloned.clone(),
        );
        let found = self
            .program_makers
            .borrow()
            .iter()
            .position(|(known, _)| *known == key);
        let index = match found {
            Some(index) => index,
            None => {
                let made = self.program_owned(SwiftExpression::name("value"), program, span)?;
                let index = self.program_makers.borrow().len();
                let declaration = Declaration::Witness {
                    name: maker_name(index),
                    generics: Vec::new(),
                    conforms: vec![Runtime::Program(ProgramName::Making).ty(Vec::new())],
                    requirements: Vec::new(),
                    members: vec![
                        Declaration::TypeAlias {
                            name: "Program".to_owned(),
                            ty: program_type.clone(),
                        },
                        Declaration::TypeAlias {
                            name: "Held".to_owned(),
                            ty: owning.clone(),
                        },
                        Declaration::Function(SwiftFunction {
                            name: "made".to_owned(),
                            is_static: true,
                            generics: Vec::new(),
                            params: vec![Param {
                                label: None,
                                name: "value".to_owned(),
                                ty: program_type,
                                inout: false,
                                escaping: true,
                            }],
                            throws: None,
                            output: owning,
                            requirements: Vec::new(),
                            body: Some(vec![Statement::Return(Some(made))]),
                        }),
                    ],
                };
                self.program_makers.borrow_mut().push((key, declaration));
                index
            }
        };
        let mut path = paths::namespace(self.module);
        path.push(maker_name(index));
        Some(SwiftType::Named {
            path,
            arguments: Vec::new(),
        })
    }

    /// The makers the module declares.
    pub(crate) fn program_maker_declarations(&self) -> Vec<Declaration> {
        self.program_makers
            .take()
            .into_iter()
            .map(|(_, declaration)| declaration)
            .collect()
    }

    /// Whether a forwarder of `proof`'s trait reads `program`'s value as generic code holds what
    /// the trait names: a comparison compares it with another of its own type, which generic code
    /// holds as the function too; any other trait names the value's type in neither its arguments
    /// nor the impl's associated types, which the forwarder takes as the impl has them.
    fn forwards_as_is(&self, program: &ProgramCallable, proof: &Proof) -> bool {
        let names_program = |ty: &Type| {
            let found = Cell::new(false);
            ty.replaced(&|part| {
                if *part == program.program {
                    found.set(true);
                }
                None
            });
            found.get()
        };
        let arguments = &proof.trait_ref.arguments;
        // An operator takes or gives the value's type itself by its side, and nothing else
        // naming it.
        if matches!(
            proof.trait_ref.trait_id,
            TraitId::Std(StdTrait::Binary(_) | StdTrait::Assign(_) | StdTrait::Unary(_))
        ) {
            let output = self.impl_associated(proof, StdAssociatedType::Output);
            return arguments
                .iter()
                .chain(output)
                .all(|ty| *ty == program.program || !names_program(ty));
        }
        if matches!(
            proof.trait_ref.trait_id,
            TraitId::Std(StdTrait::PartialEq | StdTrait::PartialOrd | StdTrait::Ord)
        ) {
            return arguments
                .iter()
                .all(|argument| *argument == program.program);
        }
        // A trait's impl for a type of the program's is the crate's own.
        let associated_name = if let ProofSource::Local(symbol) = &proof.source {
            self.context
                .index
                .implementation(*symbol)
                .is_some_and(|implementation| {
                    implementation
                        .associated_types
                        .iter()
                        .any(|associated| names_program(&associated.ty))
                })
        } else {
            false
        };
        !associated_name && !arguments.iter().any(names_program)
    }

    /// The type the impl `proof` selects gives its associated type `associated`.
    fn impl_associated(&self, proof: &Proof, associated: StdAssociatedType) -> Option<&Type> {
        let ProofSource::Local(symbol) = &proof.source else {
            return None;
        };
        self.context
            .index
            .implementation(*symbol)?
            .associated_types
            .iter()
            .find(|value| value.id == AssociatedTypeId::Std(associated))
            .map(|value| &value.ty)
    }

    /// Whether the impl `proof` selects writes its own `max`, `min` or `clamp`.
    fn writes_own_choice(&self, proof: &Proof) -> bool {
        let ProofSource::Local(symbol) = &proof.source else {
            return false;
        };
        let context = self.context;
        context
            .index
            .implementation(*symbol)
            .is_some_and(|implementation| {
                implementation.functions.iter().any(|function| {
                    matches!(
                        context
                            .index
                            .item_name(context.krate, function.symbol)
                            .as_deref(),
                        Some("max" | "min" | "clamp")
                    )
                })
            })
    }
}

/// The runtime's witness of `trait_id`, a trait of the standard library's, of a value of the
/// program's read through what holds it as a function: a reader, a writer, an iterator or a
/// hasher reads and changes the place it holds the value in, and an `Ord` calls the impl's own
/// `max`, `min` and `clamp`, which are the trait's where it writes none.
pub(crate) fn std_program_witness(trait_id: StdTrait) -> Option<ProgramName> {
    let forwarded = [
        (StdTrait::IoWrite, ProgramName::IoWrite),
        (StdTrait::IoRead, ProgramName::IoRead),
        (StdTrait::BufRead, ProgramName::IoBufRead),
        (StdTrait::Seek, ProgramName::IoSeek),
        (StdTrait::FmtWrite, ProgramName::FmtWrite),
        (StdTrait::BuildHasher, ProgramName::BuildHasher),
        (StdTrait::Iterator, ProgramName::Iterator),
        (
            StdTrait::DoubleEndedIterator,
            ProgramName::DoubleEndedIterator,
        ),
        (StdTrait::ExactSizeIterator, ProgramName::ExactSizeIterator),
        (StdTrait::IntoIterator, ProgramName::IntoIterator),
        (StdTrait::Extend, ProgramName::Extend),
        (StdTrait::Error, ProgramName::Error),
        (StdTrait::ToString, ProgramName::ToString),
        (StdTrait::Into, ProgramName::Into),
        (StdTrait::TryInto, ProgramName::TryInto),
        (StdTrait::Deref, ProgramName::Deref),
        (StdTrait::DerefMut, ProgramName::DerefMut),
        (StdTrait::Index, ProgramName::Index),
        (StdTrait::IndexMut, ProgramName::IndexMut),
        (StdTrait::SliceIndex, ProgramName::SliceIndex),
        (StdTrait::RangeBounds, ProgramName::RangeBounds),
        (StdTrait::Termination, ProgramName::Termination),
        (StdTrait::Any, ProgramName::Any),
        (StdTrait::Default, ProgramName::Default),
        (StdTrait::From, ProgramName::From),
        (StdTrait::TryFrom, ProgramName::TryFrom),
        (StdTrait::FromStr, ProgramName::FromStr),
        (StdTrait::FromIterator, ProgramName::FromIterator),
        (StdTrait::Sum, ProgramName::Sum),
        (StdTrait::Product, ProgramName::Product),
    ];
    if let Some((_, name)) = forwarded.iter().find(|(known, _)| *known == trait_id) {
        return Some(*name);
    }
    if let StdTrait::Binary(op) = trait_id {
        return Arithmetic::of(op).map(ProgramName::Operator);
    }
    if let StdTrait::Assign(op) = trait_id {
        return Arithmetic::of(op).map(ProgramName::Assign);
    }
    if let StdTrait::Unary(op) = trait_id {
        return Some(ProgramName::Unary(op));
    }
    if let StdTrait::View(view) = trait_id {
        return Some(match view {
            ViewTrait::AsRef => ProgramName::AsRef,
            ViewTrait::AsMut => ProgramName::AsMut,
            ViewTrait::Borrow => ProgramName::Borrow,
            ViewTrait::BorrowMut => ProgramName::BorrowMut,
        });
    }
    Some(match Witnessed::of(TraitId::Std(trait_id))? {
        Witnessed::Format(format) => match format {
            FmtTrait::Debug => ProgramName::Debug,
            FmtTrait::Display => ProgramName::Display,
            FmtTrait::Octal => ProgramName::Octal,
            FmtTrait::LowerHex => ProgramName::LowerHex,
            FmtTrait::UpperHex => ProgramName::UpperHex,
            FmtTrait::Binary => ProgramName::Binary,
            FmtTrait::LowerExp => ProgramName::LowerExp,
            FmtTrait::UpperExp => ProgramName::UpperExp,
            FmtTrait::Pointer => ProgramName::Pointer,
        },
        Witnessed::PartialEq => ProgramName::PartialEq,
        Witnessed::PartialOrd => ProgramName::PartialOrd,
        Witnessed::Ord => ProgramName::OrdOwn,
        Witnessed::Hash => ProgramName::Hash,
        Witnessed::Hasher => ProgramName::Hasher,
        Witnessed::Clone => ProgramName::Clone,
        Witnessed::Copy => ProgramName::Copy,
    })
}
