//! Constants generic code computes of its const parameters and types, under
//! `generic_const_exprs`: each a body of its own, which the items that name it read at the
//! arguments they give the item it is written in.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::thir::{ExprKind, Thir};
use rustc_middle::ty::{self, Ty, TyCtxt, TyKind};
use rustc_span::Span;
use rydshift_ir::call::{ComputedKey, ConstKey};
use rydshift_ir::expression::{Expression, ExpressionKind, GivenConstant};
use rydshift_ir::generics::GenericArgument;
use rydshift_ir::types::Type;

use crate::resolve::Resolver;
use crate::resolve::body::BodyResolver;

/// Whether what `thir` computes reads the type parameter at `index`.
fn reads_type(thir: &Thir<'_>, index: u32) -> bool {
    thir.exprs.iter().any(|expression| {
        expression.ty.walk().any(|part| {
            part.as_type()
                .is_some_and(|ty| matches!(ty.kind(), TyKind::Param(param) if param.index == index))
        })
    })
}

/// `thir`, the body of a constant, with `arguments` for the parameters of the item it is written
/// in. What rustc lets such a constant compute is calls, operators, casts, and constants: a
/// constant parameter in one is read as what `BodyResolver::given` says.
fn instantiated<'tcx>(
    tcx: TyCtxt<'tcx>,
    thir: &Thir<'tcx>,
    arguments: ty::GenericArgsRef<'tcx>,
) -> Thir<'tcx> {
    let mut thir = thir.clone();
    let at = |ty: Ty<'tcx>| {
        ty::EarlyBinder::bind(tcx, ty)
            .instantiate(tcx, arguments)
            .skip_norm_wip()
    };
    for expression in &mut thir.exprs.raw {
        expression.ty = at(expression.ty);
        match &mut expression.kind {
            ExprKind::Call { ty, .. } => *ty = at(*ty),
            ExprKind::ConstBlock { args, .. } | ExprKind::NamedConst { args, .. } => {
                *args = ty::EarlyBinder::bind(tcx, *args)
                    .instantiate(tcx, arguments)
                    .skip_norm_wip();
            }
            _ => {}
        }
    }
    thir
}

/// What tells `constant`, resolved as `expression`, apart from every other.
pub(in crate::resolve) fn const_key(constant: ty::Const<'_>, expression: &Expression) -> ConstKey {
    if let ExpressionKind::Computed { key, .. } = &expression.kind {
        return ConstKey::Computed(key.clone());
    }
    ConstKey::Spelled(constant.to_string())
}

impl<'tcx> Resolver<'tcx> {
    /// The constant computed in the body `def_id` at `arguments`. It is told apart by the body's
    /// path and those arguments: rustc writes such a constant as its source, which another item
    /// may repeat.
    pub(super) fn computed_constant(
        &self,
        def_id: DefId,
        arguments: ty::GenericArgsRef<'tcx>,
        span: Span,
    ) -> Option<Expression> {
        let local = def_id.as_local()?;
        let (thir, root) = self.tcx.thir_body(local).ok()?;
        let thir = thir.borrow();
        // The constant is computed in the function it is written in, which is handed what it
        // reads of layouts and bounds: it has no generics of its own. One a type names is
        // its own body. rustc checks an anonymous constant apart, as a body of its own, so
        // the function is the item it is nested in, through any closure or constant.
        let mut enclosing = self.tcx.typeck_root_def_id(def_id);
        while matches!(self.tcx.def_kind(enclosing), DefKind::AnonConst) {
            enclosing = self.tcx.typeck_root_def_id(self.tcx.parent(enclosing));
        }
        let item = if self.tcx.def_kind(enclosing).is_fn_like() {
            enclosing
        } else {
            def_id
        };
        // What the naming code gives is of its own generics, and what it is given for of the
        // item's, so each is resolved in its own.
        let given: Vec<Option<GenericArgument>> = arguments
            .iter()
            .map(|argument| {
                self.generic_arguments(std::iter::once(argument), span)
                    .pop()
            })
            .collect();
        let key = ComputedKey {
            // The body is no item, so the nearest it is nested in stands for its crate.
            item: std::iter::successors(Some(def_id), |within| self.tcx.opt_parent(*within))
                .find_map(|within| self.symbol_of(within))?,
            path: crate::resolve::item_path(self.tcx, def_id),
            given,
        };
        let within = self.enter(item);
        let generics = self.tcx.generics_of(def_id);
        let mut constants = Vec::new();
        let mut elsewhere = false;
        for (index, argument) in (0_u32..).zip(key.given.iter().cloned()) {
            let Some(argument) = argument else {
                continue;
            };
            let param = generics.param_at(usize::try_from(index).ok()?, self.tcx);
            let id = self.param_id(index, param.name, span)?;
            match argument {
                GenericArgument::Const(argument) => constants.push(GivenConstant {
                    param: id,
                    ty: self.resolve_type(
                        self.tcx
                            .type_of(param.def_id)
                            .instantiate_identity()
                            .skip_normalization(),
                        span,
                    ),
                    argument,
                }),
                GenericArgument::Type(ty) => {
                    elsewhere |= ty != Type::Parameter(id) && reads_type(&thir, index);
                }
            }
        }
        drop(within);
        // At another type than its item's, the item that names the constant computes it as its
        // own, with the layouts and the bounds it is handed of its own types.
        let naming = self.owner.get().filter(|_| elsewhere);
        let instantiated = naming.map(|_| instantiated(self.tcx, &thir, arguments));
        let item = naming.unwrap_or(item);
        let _owner = self.enter(item);
        let mut body = BodyResolver::new(self, instantiated.as_ref().unwrap_or(&thir), item);
        if naming.is_some() {
            body.given = Some(arguments);
            constants.clear();
        }
        let value = body.expr(root);
        let ty = value.ty.clone();
        let span = value.span;
        let known = self
            .computed
            .borrow()
            .iter()
            .any(|computed| computed.key == key);
        if !known {
            // One a type names is of the item it is written in, as it is no item itself.
            let symbol = std::iter::successors(Some(item), |within| self.tcx.opt_parent(*within))
                .find_map(|within| self.symbol_of(within))?;
            self.computed.borrow_mut().push(rydshift_ir::ComputedConst {
                key: key.clone(),
                item: symbol,
                body: body.finish(&[], value),
            });
        }
        Some(Expression {
            kind: ExpressionKind::Computed { key, constants },
            ty,
            span,
        })
    }
}
