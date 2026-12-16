//! A call of a function of the standard library: what its path is resolved to.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::GenericArgsRef;
use rydshift_ir::call::std_methods::StdTraitMethod;
use rydshift_ir::call::{Call, CallItem};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::need::Need;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::clone::CloneFunction;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::special::SpecialCall;
use rydshift_ir::types::Type;

use super::super::body::BodyResolver;
use super::super::paths::std_key;
use super::enclosed;
use super::site::{CallOperands, CallSite};

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The call of `def_id` at `generic_args`, a function of the standard library whose path is
    /// `external_path` where the call named it so, made at `site` with `operands`, or the
    /// expression that stands for it where it is refused.
    pub(super) fn std_library_call(
        &mut self,
        site: &CallSite<'tcx>,
        (def_id, generic_args): (DefId, GenericArgsRef<'tcx>),
        operands: CallOperands<'_>,
        external_path: Option<String>,
    ) -> Result<ExpressionKind, Box<Expression>> {
        let span = site.span;
        let path = external_path.unwrap_or_else(|| std_key(self.resolver.tcx, def_id));
        // What the back end expresses is resolved as any call is; any other need was set
        // aside or rejected before resolution.
        if let Some(need) = Need::of_std_function(&path)
            && !self.resolver.expresses(need)
        {
            self.resolver.need(span, need);
            return Err(Box::new(self.unsupported_value(site)));
        }
        let kind = if SpecialCall::parse(&path) == Some(SpecialCall::FormatArguments) {
            let template = match operands {
                CallOperands::Thir(args) => self.format_arguments(args),
                CallOperands::Resolved(_) => None,
            };
            match template {
                Some(kind) => kind,
                None => return Err(Box::new(self.unsupported_call(site, "this format template"))),
            }
        } else if SpecialCall::parse(&path) == Some(SpecialCall::CloneInto)
            && let Some(cloned) = self.cloned_into(generic_args)
        {
            self.clone_into_call(cloned, site, operands)
        } else if CloneFunction::parse(&path) == Some(CloneFunction::CloneFrom)
            && let Some(element) = self.cloned_vector(generic_args)
        {
            self.vec_clone_from_call(element, site, operands)
        } else if let Some(method) = StdTraitMethod::parse(&path)
            && !self.writes_to_std_writer(method, generic_args)
        {
            match self.std_trait_method_call(method, def_id, generic_args, site, operands) {
                Ok(kind) => kind,
                Err(unsupported) => return Err(unsupported),
            }
        } else {
            match StdItem::parse(&path)
                .map(|item| self.of_static(item))
                .or_else(|| self.io_write_item(&path, generic_args))
            {
                // An operator the standard library implements for a `NonZero` is its
                // integer's, applied to what each `NonZero` holds.
                Some(item)
                    if let Some(operation) = self.non_zero_operation(item, generic_args) =>
                {
                    return Err(Box::new(self.non_zero_operated(
                        operation,
                        def_id,
                        generic_args,
                        site,
                        operands,
                    )));
                }
                Some(item)
                    if let Some(call) =
                        self.recorded_accumulation(item, generic_args, site) =>
                {
                    // The impl is handed what it takes as it is, and makes it an iterator
                    // itself, if ever.
                    ExpressionKind::Call {
                        call,
                        arguments: self.resolved_operands(operands),
                    }
                }
                Some(StdItem::Iter(
                    general @ (IterFunction::TryFold
                    | IterFunction::TryForEach
                    | IterFunction::TryRfold
                    | IterFunction::TryFind
                    | IterFunction::TryReduce),
                )) => {
                    // Each by what its closure gives: a `ControlFlow` is held as a `Result`
                    // is, `Continue` first.
                    let (option, result) = if general == IterFunction::TryFold {
                        (IterFunction::TryFoldOption, IterFunction::TryFoldResult)
                    } else if general == IterFunction::TryRfold {
                        (IterFunction::TryRfoldOption, IterFunction::TryRfoldResult)
                    } else if general == IterFunction::TryFind {
                        (IterFunction::TryFindOption, IterFunction::TryFindResult)
                    } else if general == IterFunction::TryReduce {
                        (IterFunction::TryReduceOption, IterFunction::TryReduceResult)
                    } else {
                        (
                            IterFunction::TryForEachOption,
                            IterFunction::TryForEachResult,
                        )
                    };
                    let function = match self.ty(site.output, span).peel_references() {
                        Type::Std(StdType::Option, _) => option,
                        Type::Std(StdType::Result | StdType::ControlFlow, _) => result,
                        Type::Unit
                        | Type::Never
                        | Type::Bool
                        | Type::Char
                        | Type::Str
                        | Type::Int(_)
                        | Type::Float(_)
                        | Type::Reference { .. }
                        | Type::RawPointer { .. }
                        | Type::Tuple(_)
                        | Type::Array { .. }
                        | Type::Slice(_)
                        | Type::Function { .. }
                        | Type::TraitObject(_)
                        | Type::Host(_)
                        | Type::Adt(..)
                        | Type::Std(_, _)
                        | Type::Parameter(_)
                        | Type::Projection { .. } => {
                            self.resolver.error(
                                span,
                                "rydshift: a short-circuiting iterator method supports Option, Result and ControlFlow residuals",
                            );
                            general
                        }
                    };
                    let item = StdItem::Iter(function);
                    ExpressionKind::Call {
                        call: Call {
                            item: CallItem::Std(item),
                            type_arguments: Vec::new(),
                            selected_self_ty: None,
                            const_arguments: Vec::new(),
                            proofs: self.std_impls(item, def_id, generic_args, site),
                            layouts: self.requirement_site(def_id, generic_args, span),
                            caller: None,
                            site: None,
                            provided: None,
                        },
                        arguments: self.std_arguments(def_id, generic_args, site, operands),
                    }
                }
                // A fuse keeps a fused iterator once it ends, and drops any other: `fuse`'s,
                // and the one `flatten` and `flat_map` hold what they flatten through.
                Some(StdItem::Iter(
                    function @ (IterFunction::Fuse
                    | IterFunction::Flatten
                    | IterFunction::FlatMap),
                )) => {
                    let item = StdItem::Iter(
                        if generic_args
                            .types()
                            .next()
                            .is_some_and(|iterator| self.is_fused(iterator))
                        {
                            function.of_fused()
                        } else {
                            function
                        },
                    );
                    ExpressionKind::Call {
                        call: Call {
                            item: CallItem::Std(item),
                            type_arguments: Vec::new(),
                            selected_self_ty: None,
                            const_arguments: Vec::new(),
                            proofs: self.std_impls(item, def_id, generic_args, site),
                            layouts: None,
                            caller: None,
                            site: None,
                            provided: None,
                        },
                        arguments: self.std_arguments(def_id, generic_args, site, operands),
                    }
                }
                // A value whose type ends in an unsized one inside others is measured by
                // its tail.
                Some(item)
                    if let Some(measured) = enclosed::Measured::of(item)
                        && let Some(pointee) = generic_args.types().next() =>
                {
                    match self.enclosed(pointee) {
                        Ok(Some(enclosed)) => match self.enclosed_layout(
                            measured,
                            enclosed,
                            (def_id, generic_args),
                            site,
                            operands,
                        ) {
                            Ok(kind) => kind,
                            Err(refused) => return Err(refused),
                        },
                        Ok(None) => self.std_call(item, def_id, generic_args, site, operands),
                        Err(what) => return Err(Box::new(self.unsupported_call(site, what))),
                    }
                }
                Some(item) => self.std_call(item, def_id, generic_args, site, operands),
                None => {
                    self.resolver.error(
                        span,
                        format!(
                            "rydshift: `{}` is not supported",
                            self.resolver.tcx.def_path_str(def_id)
                        ),
                    );
                    return Err(Box::new(self.unsupported_value(site)));
                }
            }
        };
        Ok(kind)
    }
}
