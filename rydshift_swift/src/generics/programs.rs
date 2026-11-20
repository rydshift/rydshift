//! A value of a type of the program's that implements a function trait, handed to generic code
//! that takes the type parameter it instantiates as a function: the runtime's `Owning` that calls
//! the impl's method of that trait on the place that holds the value. Generic code gives it back
//! as the value again, and each other trait it is bound by is the value's, read through it
//! (`OwningProgram.swift`).

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::generics::{GenericParam, GenericParamId, Generics};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::callables::{Called, Erased, ErasedAs, ErasedOf, erased};
use super::crossed::Toward;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::runtime::thrown::panics;
use crate::runtime::{ProgramWitness, Runtime};
use crate::swift::{
    Argument, Expression as SwiftExpression, Literal, Statement, Type as SwiftType,
};
use crate::types::substituted;
use crate::witnesses::{Instantiated, Witnessed};

/// A type parameter generic code takes as a function, which a call instantiates at a type of the
/// program's that implements the function trait it is erased by.
#[derive(Clone)]
pub(crate) struct ProgramCallable {
    pub(crate) param: GenericParamId,
    /// The program's type, as the call instantiates the parameter.
    pub(crate) program: Type,
    /// What the callee holds it as, at the call's types.
    pub(crate) erased: Erased,
    /// The witness of its impl of the function trait the parameter is erased by.
    pub(crate) called: SwiftType,
    /// The witness of its `Clone`, where the call hands one.
    pub(crate) cloned: Option<SwiftType>,
}

impl ProgramCallable {
    /// The impl's method a call of the function is, by the trait the parameter is erased by.
    fn method(&self) -> &'static str {
        match self.erased.called {
            Called::Fn => "call",
            Called::FnMut => "callMut",
            Called::FnOnce => "callOnce",
        }
    }

    /// Whether a call takes the value, as `FnOnce` does.
    fn consumes(&self) -> bool {
        self.erased.called == Called::FnOnce
    }
}

/// The proof among `proofs` of `trait_id` for `ty`, a type of the program's.
pub(crate) fn program_proof<'proofs>(
    proofs: &'proofs [Proof],
    trait_id: StdTrait,
    ty: &Type,
) -> Option<&'proofs Proof> {
    proofs.iter().find(|proof| {
        proof.trait_ref.trait_id == TraitId::Std(trait_id)
            && proof.trait_ref.self_ty == *ty
            && matches!(proof.source, ProofSource::Local(_))
    })
}

impl SwiftCodegen<'_> {
    /// Each type parameter of a callee of `parent` and `own` generics taken as a function, which a
    /// call at `type_arguments` with `proofs` instantiates at a type of the program's.
    pub(crate) fn program_callables(
        &self,
        parent: Option<&Generics>,
        own: &Generics,
        type_arguments: &[Type],
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<Vec<ProgramCallable>> {
        let params: Vec<GenericParam> = parent
            .into_iter()
            .flat_map(|generics| &generics.params)
            .chain(&own.params)
            .cloned()
            .collect();
        let mut functions: Vec<Erased> = parent
            .map(|generics| erased(generics, ErasedOf::Parent))
            .unwrap_or_default();
        functions.extend(erased(own, ErasedOf::Function));
        let mut programs = Vec::new();
        for function in functions {
            let program = substituted(
                &Type::Parameter(function.param.clone()),
                &params,
                type_arguments,
            );
            if !matches!(program, Type::Adt(..)) {
                continue;
            }
            let called = match program_proof(proofs, function.called.trait_of(), &program) {
                Some(proof) => self.witness_type(proof, span)?,
                // A construction hands no proof: the witness is the type's own impl, which it
                // takes nothing to name where it is generic at nothing.
                None => match self.own_callable_impl(function.called, &program, span) {
                    Some(called) => called?,
                    None => continue,
                },
            };
            let cloned = match program_proof(proofs, StdTrait::Clone, &program) {
                Some(clone) => Some(self.witness_type(clone, span)?),
                None => None,
            };
            let erased = Erased {
                params: function
                    .params
                    .iter()
                    .map(|param| substituted(param, &params, type_arguments))
                    .collect(),
                output: substituted(&function.output, &params, type_arguments),
                ..function
            };
            programs.push(ProgramCallable {
                param: erased.param.clone(),
                program,
                erased,
                called,
                cloned,
            });
        }
        Some(programs)
    }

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
        let SwiftType::Named { arguments, .. } = &owning else {
            return self.unsupported(
                Some(span),
                "a bound of a value of the program's that generic code holds as a function that owns nothing",
            );
        };
        let forwarded = |witness: ProgramWitness| -> Option<SwiftType> {
            let own = self.witness_type(proof, span)?;
            Some(
                Runtime::Program(witness).ty(std::iter::once(own)
                    .chain(arguments.iter().cloned())
                    .collect()),
            )
        };
        // A reader or a writer reads and writes the place the function holds the value in.
        match proof.trait_ref.trait_id {
            TraitId::Std(StdTrait::IoWrite) => return forwarded(ProgramWitness::IoWrite),
            TraitId::Std(StdTrait::IoRead) => return forwarded(ProgramWitness::IoRead),
            TraitId::Std(StdTrait::BufRead) => return forwarded(ProgramWitness::IoBufRead),
            TraitId::Std(_) | TraitId::User(_) => {}
        }
        match Witnessed::of(proof.trait_ref.trait_id) {
            Some(Witnessed::Format(format)) => forwarded(match format {
                FmtTrait::Debug => ProgramWitness::Debug,
                FmtTrait::Display => ProgramWitness::Display,
                FmtTrait::Octal => ProgramWitness::Octal,
                FmtTrait::LowerHex => ProgramWitness::LowerHex,
                FmtTrait::UpperHex => ProgramWitness::UpperHex,
                FmtTrait::Binary => ProgramWitness::Binary,
                FmtTrait::LowerExp => ProgramWitness::LowerExp,
                FmtTrait::UpperExp => ProgramWitness::UpperExp,
                FmtTrait::Pointer => ProgramWitness::Pointer,
            }),
            Some(Witnessed::PartialEq) => forwarded(ProgramWitness::PartialEq),
            Some(Witnessed::PartialOrd) => forwarded(ProgramWitness::PartialOrd),
            Some(Witnessed::Ord) if self.writes_own_choice(proof) => {
                forwarded(ProgramWitness::OrdOwn)
            }
            Some(Witnessed::Ord) => forwarded(ProgramWitness::Ord),
            Some(Witnessed::Hash) => forwarded(ProgramWitness::Hash),
            Some(Witnessed::Clone) => Some(Runtime::OwningClone.ty(arguments.clone())),
            Some(Witnessed::Copy) => Some(Runtime::OwningCopy.ty(arguments.clone())),
            Some(Witnessed::Hasher) | None => self.unsupported(
                Some(span),
                "this trait of a value of the program's that generic code takes as a function",
            ),
        }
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

    /// The witness of `program`'s own impl of `called`'s trait, of the crate's, where it is generic
    /// at nothing: nothing where it has none, and a refusal where it is generic, which only a
    /// call's proofs can name.
    fn own_callable_impl(
        &self,
        called: Called,
        program: &Type,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        let implementation = self
            .context
            .index
            .implementations()
            .find(|implementation| {
                implementation.trait_ref.as_ref().is_some_and(|trait_ref| {
                    trait_ref.trait_id == TraitId::Std(called.trait_of())
                        && implementation.self_ty == *program
                })
            })?;
        if !implementation.generics.params.is_empty() {
            return Some(self.unsupported(
                Some(span),
                "a value of the program's whose function trait's impl is generic, written into a type that holds it as a function",
            ));
        }
        Some(self.laid_witness(
            implementation,
            Instantiated {
                types: &[],
                proofs: &[],
                consts: &[],
                self_type: Some(program),
            },
            Vec::new(),
            span,
        ))
    }

    /// The `Owning` type generic code holds `program` as.
    pub(crate) fn program_owning_type(
        &self,
        program: &ProgramCallable,
        span: SpanId,
    ) -> Option<SwiftType> {
        self.erased_type(&program.erased, Some(span))
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// `value`, a value of `program`'s type or the function made of it, as the side `toward`
    /// holds it: the `Owning` of it toward the callee, and the value again toward the caller.
    pub(super) fn crossed_program(
        &mut self,
        value: SwiftExpression,
        program: &ProgramCallable,
        toward: Toward,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        match (toward, program.erased.held) {
            (Toward::Callee, ErasedAs::Owning) => self.program_owned(value, program, span),
            (Toward::Callee, ErasedAs::Function) => {
                Some(self.program_owned(value, program, span)?.member("function"))
            }
            (Toward::Caller, ErasedAs::Owning) => self.program_given_back(value, program, span),
            (Toward::Caller, ErasedAs::Function) => self.module.unsupported(
                Some(span),
                "a value of the program's given back by generic code that holds it as a function that owns nothing",
            ),
        }
    }

    /// `value`, a box of a value of `program`'s type or the function made of it, as the side
    /// `toward` holds it: a box of a function is its `Owning`, which owns what the box held.
    pub(super) fn crossed_program_box(
        &mut self,
        value: SwiftExpression,
        program: &ProgramCallable,
        toward: Toward,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        match toward {
            Toward::Callee => self.crossed_program(value.member("value"), program, toward, span),
            Toward::Caller => {
                let held = self.crossed_program(value, program, toward, span)?;
                Some(Runtime::Box.value().call(vec![held]))
            }
        }
    }

    /// `value`, of `program`'s type, as the `Owning` generic code takes it as, which owns it.
    pub(crate) fn program_owned(
        &mut self,
        value: SwiftExpression,
        program: &ProgramCallable,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let owning = self.module.program_owning_type(program, span)?;
        let call = self.program_call(program, span)?;
        let glue = if self.module.has_glue(&program.program, span)? {
            self.module.dropping_closure(&program.program, span)?
        } else {
            SwiftExpression::Literal(Literal::Nil)
        };
        let clone = match &program.cloned {
            Some(witness) => self.program_clone(program, witness, span)?,
            None => SwiftExpression::Literal(Literal::Nil),
        };
        Some(
            SwiftExpression::TypeName(owning)
                .member("program")
                .call_with(vec![
                    Argument {
                        label: Some("holding".to_owned()),
                        value,
                    },
                    Argument {
                        label: Some("consumes".to_owned()),
                        value: SwiftExpression::Literal(Literal::Bool(program.consumes())),
                    },
                    Argument::unlabelled(call),
                    Argument {
                        label: Some("drop".to_owned()),
                        value: glue,
                    },
                    Argument {
                        label: Some("clone".to_owned()),
                        value: clone,
                    },
                ]),
        )
    }

    /// `place`, a `MutRef` of a value of `program`'s type generic code is lent, as the `Owning` it
    /// calls through the borrow, which drops nothing.
    pub(crate) fn program_lent(
        &mut self,
        place: SwiftExpression,
        program: &ProgramCallable,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let owning = self.module.program_owning_type(program, span)?;
        let call = self.program_call(program, span)?;
        Some(
            SwiftExpression::TypeName(owning)
                .member("lent")
                .call_with(vec![
                    Argument::unlabelled(place),
                    Argument::unlabelled(call),
                ]),
        )
    }

    /// `place`, a `MutRef` of a value of `program`'s type generic code is lent mutably, as the
    /// `MutRef` of one `Owning` lent over it: what a call changes is the caller's, and what generic
    /// code writes through it is written to the caller's place as the value it was made of.
    pub(crate) fn program_lent_place(
        &mut self,
        place: SwiftExpression,
        program: &ProgramCallable,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let place = self.spill(place, out);
        let lent = self.program_lent(place.clone(), program, span)?;
        let lent = self.spill(lent, out);
        let owning = self.module.program_owning_type(program, span)?;
        let written = self.fresh("written");
        let given_back = self.program_given_back(SwiftExpression::name(&written), program, span)?;
        Some(
            SwiftExpression::TypeName(Runtime::MutRef.ty(vec![owning.clone()])).call_with(vec![
                Argument {
                    label: Some("get".to_owned()),
                    value: SwiftExpression::Closure {
                        params: Vec::new(),
                        throws: None,
                        output: owning.clone(),
                        body: vec![Statement::Return(Some(lent))],
                    },
                },
                Argument {
                    label: Some("set".to_owned()),
                    value: SwiftExpression::Closure {
                        params: vec![(written, owning)],
                        throws: None,
                        output: SwiftType::unit(),
                        body: vec![Statement::Assign {
                            target: place.member("value"),
                            value: given_back,
                        }],
                    },
                },
            ]),
        )
    }

    /// `value`, an `Owning` made of a value of `program`'s type, as the value again.
    pub(crate) fn program_given_back(
        &mut self,
        value: SwiftExpression,
        program: &ProgramCallable,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let ty = self.ty(&program.program, span)?;
        Some(
            value
                .member("programValue")
                .call(vec![SwiftExpression::Metatype(ty)]),
        )
    }

    /// The closure that calls the impl's method on the place of the program's value, handed what
    /// generic code calls the function with, and the locations a located one is handed, which an
    /// impl of a function trait reports none of.
    fn program_call(&mut self, program: &ProgramCallable, span: SpanId) -> Option<SwiftExpression> {
        let place = self.fresh("place");
        let program_type = self.ty(&program.program, span)?;
        let mut params = vec![(place.clone(), Runtime::MutRef.ty(vec![program_type]))];
        let mut taken = Vec::new();
        for param in &program.erased.params {
            let name = self.fresh("argument");
            params.push((name.clone(), self.ty(param, span)?));
            taken.push(SwiftExpression::name(&name));
        }
        if program.erased.located {
            params.push((self.fresh("caller"), Runtime::Location.ty(Vec::new())));
            params.push((self.fresh("trait_caller"), Runtime::Location.ty(Vec::new())));
        }
        // The impl's method takes what it is called with as Rust's tuple of them.
        let arguments = match taken.len() {
            1 => Runtime::Tuple1.value().call(taken),
            _ => SwiftExpression::Tuple(taken),
        };
        let receiver = if program.erased.called == Called::FnMut {
            SwiftExpression::name(&place)
        } else {
            SwiftExpression::name(&place).member("value")
        };
        let called = SwiftExpression::TypeName(program.called.clone())
            .member(program.method())
            .call(vec![receiver, arguments])
            .tried();
        Some(SwiftExpression::Closure {
            params,
            throws: Some(panics()),
            output: self.ty(&program.erased.output, span)?,
            body: vec![Statement::Return(Some(called))],
        })
    }

    /// The closure that clones the program's value by `witness`, its `Clone`, at the location it
    /// is handed.
    fn program_clone(
        &mut self,
        program: &ProgramCallable,
        witness: &SwiftType,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let value = self.fresh("cloned");
        let location = self.fresh("location");
        let ty = self.ty(&program.program, span)?;
        let cloned = SwiftExpression::TypeName(witness.clone())
            .member("clone")
            .call_with(vec![
                Argument::unlabelled(SwiftExpression::name(&value)),
                Argument {
                    label: Some("at".to_owned()),
                    value: SwiftExpression::name(&location),
                },
            ])
            .tried();
        Some(SwiftExpression::Closure {
            params: vec![
                (value, ty.clone()),
                (location, Runtime::Location.ty(Vec::new())),
            ],
            throws: Some(panics()),
            output: ty,
            body: vec![Statement::Return(Some(cloned))],
        })
    }
}
