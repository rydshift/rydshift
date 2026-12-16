//! A call of a function of `std::process` that runs a child, or of a method of one of its types:
//! a static of the runtime's `Process`, handed the bytes of each text and path it views by
//! `AsRef`, and the stream it takes as the `Stdio` its `Into` makes of it. What it takes by value
//! to view drops as it returns.

use rydshift_ir::call::{Call, Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::descriptors::DescriptorTrait;
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::std_item::process::{ProcessFunction, ProcessType, ProcessViewed};
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::{SpanId, StdPanicSite};
use rydshift_ir::types::{Type, Tys};

use super::library::called::{Called, Panics};
use crate::body::Lowering;
use crate::body::locations::std_location;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Statement};

/// Whether `proof` is of `AsRef` of what `viewed` names.
fn views_as(proof: &Proof, viewed: ProcessViewed) -> bool {
    proof.trait_ref.trait_id == TraitId::Std(StdTrait::View(ViewTrait::AsRef))
        && match (viewed, proof.trait_ref.types().next()) {
            (ProcessViewed::OsStr, Some(Type::Std(StdType::Path(PathType::OsStr), _)))
            | (ProcessViewed::Path, Some(Type::Std(StdType::Path(PathType::Path), _))) => true,
            (ProcessViewed::OsStr | ProcessViewed::Path, _) => false,
        }
}

/// Whether the runtime's function may panic: those that run a view or drop glue of the
/// program's, and those that grow a vector of what a child wrote.
const fn may_panic(function: ProcessFunction) -> bool {
    matches!(
        function,
        ProcessFunction::CommandArgs
            | ProcessFunction::CommandEnvs
            | ProcessFunction::CommandStatus
            | ProcessFunction::CommandOutput
            | ProcessFunction::ChildWaitWithOutput
            | ProcessFunction::BorrowedFdBorrowRaw
    )
}

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn process_call(
        &mut self,
        function: ProcessFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if function.takes_iterator() {
            return self.process_iterated(function, call, arguments, span, out);
        }
        let mut values = self.operands(arguments.iter(), out)?;
        // What a child runs before it executes is kept as a box of it is: the `Owning` of the
        // callable, which a closure owning a value with glue is already.
        if function == ProcessFunction::CommandPreExec
            && let (Some(callable), Some(value)) = (arguments.get(1), values.get_mut(1))
            && !self.module.is_owning(&callable.ty)
        {
            *value = if crate::types::is_pointer(&callable.ty) {
                crate::runtime::owning::owning_of_pointer(value.clone())
            } else {
                crate::runtime::owning::owning_of(value.clone())
            };
        }
        // The stream is made a `Stdio` by the `Into` it is bound by, where it is not one.
        if let Some(site) = function.stream_site()
            && let (Some(argument), Some(value)) = (arguments.get(1), values.get_mut(1))
            && argument.ty != Type::Std(StdType::Process(ProcessType::Stdio), Tys::new(Vec::new()))
        {
            let Some(proof) = call
                .proofs
                .iter()
                .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Into))
            else {
                self.module.error(
                    span,
                    "rydshift: a child's stream without the `Into<Stdio>` it is bound by",
                );
                return None;
            };
            *value = SwiftExpression::Call {
                callee: Box::new(
                    SwiftExpression::TypeName(self.module.witness_type(proof, span)?)
                        .member("into"),
                ),
                arguments: vec![
                    Argument {
                        label: None,
                        value: value.clone(),
                    },
                    Argument {
                        label: Some("at".to_owned()),
                        value: std_location(StdPanicSite::Library(site)),
                    },
                ],
            }
            .tried();
        }
        let first = usize::from(function.has_receiver());
        let mut dropped = Vec::new();
        for ((argument, value), viewed) in arguments
            .iter()
            .zip(values.iter_mut())
            .skip(first)
            .zip(function.viewed().iter().copied())
        {
            let Some(proof) = call
                .proofs
                .iter()
                .find(|proof| proof.trait_ref.self_ty == argument.ty && views_as(proof, viewed))
            else {
                self.module.error(
                    span,
                    "rydshift: a process function without the `AsRef` it views its operand by",
                );
                return None;
            };
            let held = if self.module.has_glue(&argument.ty, span)? {
                let held = self.spill(value.clone(), out);
                dropped.extend(self.module.drop_value(&argument.ty, held.clone(), span)?);
                held
            } else {
                value.clone()
            };
            *value = SwiftExpression::TypeName(self.module.witness_type(proof, span)?)
                .member("asRef")
                .call(vec![held])
                .tried();
        }
        if function == ProcessFunction::Fchown {
            self.lent_descriptor(call, arguments, &mut values, &mut dropped, span, out)?;
        }
        let panics = if may_panic(function) {
            Panics::May
        } else {
            Panics::Never
        };
        let made = self.runtime_call_values(
            Called::Made(Runtime::Process, function.runtime_name()),
            panics,
            values,
            span,
        )?;
        self.dropping_after(made, dropped, output, span)
    }

    /// `fchown`'s descriptor, lent by the `AsFd` it is bound by; what lends it drops as the call
    /// returns.
    fn lent_descriptor(
        &mut self,
        call: &'ir Call,
        arguments: &'ir [Expression],
        values: &mut [SwiftExpression],
        dropped: &mut Vec<Statement>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let as_fd = TraitId::Std(StdTrait::Descriptor(DescriptorTrait::AsFd));
        let proof = call
            .proofs
            .iter()
            .find(|proof| proof.trait_ref.trait_id == as_fd);
        let (Some(proof), Some(argument), Some(value)) =
            (proof, arguments.first(), values.first_mut())
        else {
            self.module.error(
                span,
                "rydshift: `fchown` without the descriptor it lends by `AsFd`",
            );
            return None;
        };
        let held = if self.module.has_glue(&argument.ty, span)? {
            let held = self.spill(value.clone(), out);
            dropped.extend(self.module.drop_value(&argument.ty, held.clone(), span)?);
            held
        } else {
            value.clone()
        };
        *value = SwiftExpression::TypeName(self.module.witness_type(proof, span)?)
            .member("asFd")
            .call(vec![held])
            .tried();
        Some(())
    }

    /// `args` or `envs` of the command and the iterable `arguments` hold, handed the witnesses
    /// of its `IntoIterator`, of the `AsRef` each part of an item is viewed by, an argument or a
    /// name and its value, and its items' glue.
    fn process_iterated(
        &mut self,
        function: ProcessFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let iterable = call
            .proofs
            .iter()
            .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::IntoIterator));
        // The bounds are in the order the function declares them: the argument's, or the
        // name's and then the value's.
        let views: Vec<&Proof> = call
            .proofs
            .iter()
            .filter(|proof| views_as(proof, ProcessViewed::OsStr))
            .collect();
        let item = match (function == ProcessFunction::CommandEnvs, views.as_slice()) {
            (true, [name, value]) => Some(Type::Tuple(Tys::new(vec![
                name.trait_ref.self_ty.clone(),
                value.trait_ref.self_ty.clone(),
            ]))),
            (false, [view]) => Some(view.trait_ref.self_ty.clone()),
            (true | false, _) => None,
        };
        let (Some(iterable), Some(item)) = (iterable, item) else {
            self.module.error(
                span,
                "rydshift: a command's `args` or `envs` without its iterator or the views of its items",
            );
            return None;
        };
        let mut values = self.operands(arguments.iter(), out)?;
        values.push(SwiftExpression::Metatype(
            self.module.witness_type(iterable, span)?,
        ));
        for view in views {
            values.push(SwiftExpression::Metatype(
                self.module.witness_type(view, span)?,
            ));
        }
        values.push(SwiftExpression::Metatype(
            self.module.drop_glue_type(&item, span)?,
        ));
        self.runtime_call_values(
            Called::Made(Runtime::Process, function.runtime_name()),
            Panics::May,
            values,
            span,
        )
    }
}
