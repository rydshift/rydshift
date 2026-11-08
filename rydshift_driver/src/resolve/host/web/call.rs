//! A call of a web binding: the operation on the platform, with how each value crosses.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgs, GenericArgsRef, Ty, TyKind, Unnormalized};
use rustc_span::Span;
use rydshift_ir::call::{Call, CallItem};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::host::web::{Conversion, PromiseGiven, RuntimeOperation, WebCall, WebOperation};
use rydshift_ir::host::{HostCall, HostPlatform};
use rydshift_ir::item::Param;
use rydshift_ir::std_item::StdType;

use super::conversion::{holds_arguments, holds_token, unreceivable};
use crate::resolve::body::BodyResolver;
use crate::resolve::calls::{CallOperands, CallSite};
use crate::resolve::host::attribute::{Binding, HostItem, HostTypeKind, WebItem};
use crate::resolve::paths::std_path;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The body of the host binding `def_id`: its operation over `params`, for where the
    /// binding is a value or a member of a record rather than called.
    pub(in crate::resolve) fn host_body(
        &mut self,
        def_id: DefId,
        binding: Binding,
        params: &[Param],
    ) -> Expression {
        let tcx = self.resolver.tcx;
        let span = tcx.def_span(def_id);
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(def_id)
                .instantiate_identity()
                .skip_normalization(),
        );
        let inputs = signature.inputs().to_vec();
        let site = CallSite {
            span,
            fn_span: span,
            output: signature.output(),
            operands: inputs.clone(),
            underlying: inputs,
            thir: None,
        };
        let operands = params
            .iter()
            .map(|param| Expression {
                kind: ExpressionKind::Local(param.local),
                ty: param.ty.clone(),
                span: param.span,
            })
            .collect();
        self.host_call(
            &site,
            def_id,
            GenericArgs::identity_for_item(tcx, def_id),
            binding,
            CallOperands::Resolved(operands),
        )
    }

    /// The call of the host binding `def_id` made at `site`.
    pub(in crate::resolve) fn host_call(
        &mut self,
        site: &CallSite<'tcx>,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        binding: Binding,
        operands: CallOperands<'_>,
    ) -> Expression {
        let span = site.span;
        if !self.resolver.reaches(HostPlatform::Web, def_id, span) {
            return self.unsupported_value(site);
        }
        let tcx = self.resolver.tcx;
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(def_id)
                .instantiate(tcx, generic_args)
                .skip_normalization(),
        );
        let inputs: Vec<Ty<'tcx>> = signature.inputs().to_vec();
        let Some(mut call) = self.host_operation(binding, &inputs, signature.output(), span) else {
            return self.unsupported_value(site);
        };
        if matches!(
            call.operation,
            WebOperation::Runtime(RuntimeOperation::SpawnWorker)
        ) {
            let Some(entry) = self.worker_entry(&operands, generic_args, span) else {
                return self.unsupported_value(site);
            };
            if let Some(operand) = call.operands.get_mut(1) {
                *operand = Conversion::Entry(entry);
            }
        }
        let proofs = match call.operation {
            WebOperation::Runtime(RuntimeOperation::Spawn) => {
                self.call_proofs(def_id, generic_args, span)
            }
            _ => Vec::new(),
        };
        Expression {
            kind: ExpressionKind::Call {
                call: Call {
                    item: CallItem::Host(Box::new(HostCall::Web(call))),
                    type_arguments: generic_args.types().map(|ty| self.ty(ty, span)).collect(),
                    selected_self_ty: None,
                    const_arguments: Vec::new(),
                    proofs,
                    layouts: None,
                    caller: self.call_caller(def_id, generic_args, site.fn_span),
                    site: Some(self.caller(site.fn_span)),
                },
                arguments: self.resolved_operands(operands),
            },
            ty: self.ty(site.output, span),
            span: self.resolver.span(span),
        }
    }

    /// The operation of `binding` over values of `inputs`, giving `output`, with how each
    /// crosses: `None` once what does not fit is reported.
    fn host_operation(
        &self,
        binding: Binding,
        inputs: &[Ty<'tcx>],
        output: Ty<'tcx>,
        span: Span,
    ) -> Option<WebCall> {
        let resolver = self.resolver;
        // A feature's token is checked by rustc and handed to nothing: it is no parameter of
        // the operation's.
        let handed: Vec<Ty<'tcx>> = inputs
            .iter()
            .copied()
            .filter(|input| !self.is_token(*input))
            .collect();
        // Everything but a global is an operation on an object handed first: the object
        // itself, or the scope the operation runs in.
        let receiver = match &binding.operation {
            WebOperation::Global(_) => Arity::Free,
            WebOperation::Method(_)
            | WebOperation::Getter(_)
            | WebOperation::Setter(_)
            | WebOperation::StaticMethod { .. }
            | WebOperation::StaticGetter { .. }
            | WebOperation::Constructor(_)
            | WebOperation::Namespace { .. }
            | WebOperation::Upcast
            | WebOperation::InstanceOf(_)
            | WebOperation::Same
            | WebOperation::Identity
            | WebOperation::Detect(_)
            | WebOperation::Runtime(
                RuntimeOperation::Callback
                | RuntimeOperation::Revoke
                | RuntimeOperation::Spawn
                | RuntimeOperation::PollPromise
                | RuntimeOperation::Describe
                | RuntimeOperation::SpawnWorker
                | RuntimeOperation::PostMessage
                | RuntimeOperation::ReceiveMessage
                | RuntimeOperation::MessagePort
                | RuntimeOperation::TerminateWorker,
            ) => Arity::Receiver,
        };
        let expected = match &binding.operation {
            WebOperation::Global(_) => Some(0),
            WebOperation::Getter(_)
            | WebOperation::StaticGetter { .. }
            | WebOperation::Upcast
            | WebOperation::InstanceOf(_)
            | WebOperation::Identity
            | WebOperation::Detect(_)
            | WebOperation::Runtime(
                RuntimeOperation::Revoke
                | RuntimeOperation::Describe
                | RuntimeOperation::MessagePort
                | RuntimeOperation::TerminateWorker,
            ) => Some(1),
            WebOperation::Setter(_)
            | WebOperation::Same
            | WebOperation::Runtime(
                RuntimeOperation::Callback
                | RuntimeOperation::Spawn
                | RuntimeOperation::PollPromise
                | RuntimeOperation::SpawnWorker
                | RuntimeOperation::PostMessage
                | RuntimeOperation::ReceiveMessage,
            ) => Some(2),
            WebOperation::Method(_)
            | WebOperation::StaticMethod { .. }
            | WebOperation::Constructor(_)
            | WebOperation::Namespace { .. } => None,
        };
        let fits = match (receiver, expected) {
            (_, Some(count)) => handed.len() == count,
            (Arity::Receiver, None) => !handed.is_empty(),
            (Arity::Free, None) => true,
        };
        if !fits {
            resolver.error(
                span,
                "rydshift: this host binding does not take the parameters its operation does",
            );
            return None;
        }
        if binding.variadic
            && !inputs
                .last()
                .is_some_and(|last| matches!(last.peel_refs().kind(), TyKind::Slice(_)))
        {
            resolver.error(span, "rydshift: a variadic host binding takes a slice last");
            return None;
        }
        let operands = match &binding.operation {
            WebOperation::Runtime(RuntimeOperation::Spawn) => {
                vec![Conversion::Same, Conversion::Future]
            }
            // The runtime takes these as they are: a message is written by the codec its side
            // holds, and a worker's function is named where it is spawned.
            WebOperation::Runtime(
                RuntimeOperation::PollPromise
                | RuntimeOperation::Revoke
                | RuntimeOperation::Describe
                | RuntimeOperation::SpawnWorker
                | RuntimeOperation::PostMessage
                | RuntimeOperation::ReceiveMessage
                | RuntimeOperation::MessagePort
                | RuntimeOperation::TerminateWorker,
            ) => vec![Conversion::Same; inputs.len()],
            WebOperation::Method(_)
            | WebOperation::Getter(_)
            | WebOperation::Setter(_)
            | WebOperation::StaticMethod { .. }
            | WebOperation::StaticGetter { .. }
            | WebOperation::Constructor(_)
            | WebOperation::Global(_)
            | WebOperation::Namespace { .. }
            | WebOperation::Upcast
            | WebOperation::InstanceOf(_)
            | WebOperation::Same
            | WebOperation::Identity
            | WebOperation::Detect(_)
            | WebOperation::Runtime(RuntimeOperation::Callback) => {
                let mut operands = Vec::new();
                for input in inputs {
                    let operand = resolver.conversion(*input, span)?;
                    if !matches!(operand, Conversion::Token) && holds_token(&operand) {
                        resolver.error(
                            span,
                            format!("rydshift: `{input}` holds a feature's token, which is never handed to the platform"),
                        );
                        return None;
                    }
                    operands.push(operand);
                }
                operands
            }
        };
        let output = match &binding.operation {
            WebOperation::Detect(_) => self.present(output, span)?,
            // What a message carries is read by the codec its side holds.
            WebOperation::Runtime(
                RuntimeOperation::PollPromise | RuntimeOperation::ReceiveMessage,
            ) => Conversion::Same,
            WebOperation::Method(_)
            | WebOperation::Getter(_)
            | WebOperation::Setter(_)
            | WebOperation::StaticMethod { .. }
            | WebOperation::StaticGetter { .. }
            | WebOperation::Constructor(_)
            | WebOperation::Global(_)
            | WebOperation::Namespace { .. }
            | WebOperation::Upcast
            | WebOperation::InstanceOf(_)
            | WebOperation::Same
            | WebOperation::Identity
            | WebOperation::Runtime(
                RuntimeOperation::Callback
                | RuntimeOperation::Revoke
                | RuntimeOperation::Spawn
                | RuntimeOperation::Describe
                | RuntimeOperation::SpawnWorker
                | RuntimeOperation::PostMessage
                | RuntimeOperation::MessagePort
                | RuntimeOperation::TerminateWorker,
            ) => self.output_conversion(&binding, output, span)?,
        };
        // A struct of the operation's arguments is handed as those arguments: it is the last
        // operand, and nothing else holds one.
        let misplaced = match operands.split_last() {
            Some((Conversion::Arguments { fields, .. }, leading)) => {
                fields.iter().chain(leading).any(holds_arguments)
            }
            Some((last, leading)) => holds_arguments(last) || leading.iter().any(holds_arguments),
            None => false,
        };
        if misplaced || holds_arguments(&output) {
            resolver.error(
                span,
                "rydshift: an operation's arguments are the last parameter of its binding, and nothing else holds them",
            );
            return None;
        }
        Some(WebCall {
            operation: binding.operation,
            operands,
            variadic: binding.variadic,
            output,
        })
    }

    /// How what the platform gives becomes `output`: a promise's future, a `Result` of what it
    /// throws, or the value. A union in it has a way to tell each of its variants.
    fn output_conversion(
        &self,
        binding: &Binding,
        output: Ty<'tcx>,
        span: Span,
    ) -> Option<Conversion> {
        let conversion = self.given_conversion(binding, output, span)?;
        if let Some(fault) = unreceivable(&conversion) {
            self.resolver.error(span, fault.message(output));
            return None;
        }
        Some(conversion)
    }

    fn given_conversion(
        &self,
        binding: &Binding,
        output: Ty<'tcx>,
        span: Span,
    ) -> Option<Conversion> {
        let resolver = self.resolver;
        if binding.promise {
            // `Option` of the future, where an engine that predates the promise gives nothing.
            let (output, given) = match self.option_of_promise(output) {
                Some(future) => (future, PromiseGiven::WhereShipped),
                None => (output, PromiseGiven::Always),
            };
            let settled = match output.kind() {
                TyKind::Adt(adt, args)
                    if matches!(
                        resolver.host_item(adt.did()),
                        Some(HostItem::Web(WebItem::Type(HostTypeKind::Promise)))
                    ) =>
                {
                    args.types().next()
                }
                _ => None,
            };
            let Some(settled) = settled else {
                resolver.error(
                    span,
                    "rydshift: a host binding of a promise gives the crate's promise future",
                );
                return None;
            };
            return Some(if binding.throws {
                let (value, error) = self.result_parts(settled, span)?;
                Conversion::Promise {
                    value: Box::new(resolver.conversion(value, span)?),
                    exceptions: Some(resolver.exceptions(error, span)?),
                    given,
                }
            } else {
                Conversion::Promise {
                    value: Box::new(resolver.conversion(settled, span)?),
                    exceptions: None,
                    given,
                }
            });
        }
        if binding.throws {
            let (value, error) = self.result_parts(output, span)?;
            return Some(Conversion::Attempt {
                value: Box::new(resolver.conversion(value, span)?),
                exceptions: resolver.exceptions(error, span)?,
            });
        }
        resolver.conversion(output, span)
    }

    /// `Promised<T>` of `Option<Promised<T>>`, the crate's promise future.
    fn option_of_promise(&self, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
        let tcx = self.resolver.tcx;
        let TyKind::Adt(option, args) = ty.kind() else {
            return None;
        };
        if StdType::parse(&std_path(tcx, option.did())) != Some(StdType::Option) {
            return None;
        }
        let future = args.types().next()?;
        match future.kind() {
            TyKind::Adt(adt, _)
                if matches!(
                    self.resolver.host_item(adt.did()),
                    Some(HostItem::Web(WebItem::Type(HostTypeKind::Promise)))
                ) =>
            {
                Some(future)
            }
            _ => None,
        }
    }

    /// `T` and `E` of `Result<T, E>`.
    fn result_parts(&self, ty: Ty<'tcx>, span: Span) -> Option<(Ty<'tcx>, Ty<'tcx>)> {
        let tcx = self.resolver.tcx;
        if let TyKind::Adt(adt, args) = ty.kind()
            && StdType::parse(&std_path(tcx, adt.did())) == Some(StdType::Result)
            && let [value, error] = args.types().collect::<Vec<_>>().as_slice()
        {
            return Some((*value, *error));
        }
        self.resolver.error(
            span,
            "rydshift: a host binding that throws gives a `Result`",
        );
        None
    }

    /// Whether `ty` is a feature's token.
    fn is_token(&self, ty: Ty<'tcx>) -> bool {
        matches!(ty.kind(), TyKind::Adt(adt, _) if matches!(self.resolver.host_item(adt.did()), Some(HostItem::Web(WebItem::Token))))
    }

    /// `Option<Token>`, a token being a struct of the crate whose fields are all `()`.
    fn present(&self, output: Ty<'tcx>, span: Span) -> Option<Conversion> {
        let tcx = self.resolver.tcx;
        let output = tcx
            .try_normalize_erasing_regions(self.typing_env, Unnormalized::new_wip(output))
            .unwrap_or(output);
        if let TyKind::Adt(option, args) = output.kind()
            && StdType::parse(&std_path(tcx, option.did())) == Some(StdType::Option)
            && let Some(token) = args.types().next()
            && let TyKind::Adt(token_adt, token_args) = token.kind()
            && token_adt.is_struct()
            && token_adt
                .all_fields()
                .all(|field| field.ty(tcx, token_args).skip_normalization().is_unit())
            && let Some(adt) = self.resolver.symbol_of(token_adt.did())
        {
            return Some(Conversion::Present {
                adt,
                fields: token_adt.all_fields().count(),
            });
        }
        self.resolver.error(
            span,
            "rydshift: feature detection gives `Option` of a token whose fields are all `()`",
        );
        None
    }
}

#[derive(Clone, Copy)]
enum Arity {
    /// The first parameter is the object the operation is on.
    Receiver,
    /// The operation is on nothing it is handed.
    Free,
}
