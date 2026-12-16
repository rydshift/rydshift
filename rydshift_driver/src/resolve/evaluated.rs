//! The value rustc evaluates a constant or a static to. An initializer runs as the crate is
//! compiled, so the value is all the program has of it: one whose initializer needs what the
//! output language has no form for, a raw pointer read or a call only an island runs, is its
//! value, read off rustc's interpreter.

use rustc_abi::{FieldIdx, Size, VariantIdx};
use rustc_const_eval::const_eval::{CompileTimeInterpCx, mk_eval_cx_for_const_val};
use rustc_const_eval::interpret::{GlobalAlloc, OpTy, Projectable};
use rustc_hir::def::DefKind;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::mir::ConstValue;
use rustc_middle::ty::{self, GenericArgsRef, InstanceKind, Ty, TyKind, TypingEnv};
use rustc_span::Span;
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::constructor::StdConstructor;
use rydshift_ir::expression::{Expression, ExpressionKind, Literal};
use rydshift_ir::std_item::StdType;

use super::Resolver;
use super::literals::scalar_literal;
use super::paths::std_path;

/// A value rustc evaluated, each part with its type.
#[derive(Clone, Debug)]
pub(in crate::resolve) struct Evaluated<'tcx> {
    ty: Ty<'tcx>,
    kind: EvaluatedKind<'tcx>,
}

#[derive(Clone, Debug)]
enum EvaluatedKind<'tcx> {
    Literal(Literal),
    /// A reference to a static, as the static's own place.
    Static(DefId),
    /// A reference to memory of the constant's own, as the borrow of what it holds.
    Borrow(Box<Evaluated<'tcx>>),
    /// A reference to a slice, as the borrow of an array of its elements, unsized.
    Slice(Box<Evaluated<'tcx>>),
    /// A function of the crate's made a pointer.
    Function(DefId),
    Tuple(Vec<Evaluated<'tcx>>),
    Array(Vec<Evaluated<'tcx>>),
    /// A struct or an enum of the crate.
    Adt {
        adt: DefId,
        arguments: GenericArgsRef<'tcx>,
        variant: VariantIdx,
        fields: Vec<Evaluated<'tcx>>,
    },
    /// A variant of the standard library's that a constructor makes.
    Std {
        constructor: StdConstructor,
        fields: Vec<Evaluated<'tcx>>,
    },
}

impl<'tcx> Resolver<'tcx> {
    /// The value of `def`, a constant or a static generic at nothing, as rustc evaluated it,
    /// where every part of it is one an expression makes.
    fn evaluate_item(&self, def: LocalDefId) -> Option<Evaluated<'tcx>> {
        let tcx = self.tcx;
        if tcx.generics_of(def).count() != 0 {
            return None;
        }
        let ty = tcx.type_of(def).instantiate_identity().skip_normalization();
        let value = match tcx.def_kind(def) {
            DefKind::Const | DefKind::AssocConst => tcx.const_eval_poly(def.to_def_id()).ok()?,
            // A static's memory is read where rustc keeps it, which a mutable one's is not.
            DefKind::Static { mutability, .. } if !mutability.is_mut() => ConstValue::Indirect {
                alloc_id: tcx.reserve_and_set_static_alloc(def.to_def_id()),
                offset: Size::ZERO,
            },
            _ => return None,
        };
        let (interpreter, operand) = mk_eval_cx_for_const_val(
            tcx.at(tcx.def_span(def)),
            TypingEnv::fully_monomorphized(),
            value,
            ty,
        )?;
        Reader {
            resolver: self,
            interpreter: &interpreter,
        }
        .read(&operand)
    }

    /// Whether the constant or static whose initializer `def` is part of is valued by what rustc
    /// evaluated it to, which it is from now on.
    pub(in crate::resolve) fn valued_by_evaluation(&self, def: LocalDefId) -> bool {
        let Some(root) = evaluated_owner(self.tcx, def) else {
            return false;
        };
        if self.evaluated.borrow().contains_key(&root) {
            return true;
        }
        match self.evaluate_item(root) {
            Some(evaluated) => {
                self.evaluated.borrow_mut().insert(root, evaluated);
                true
            }
            None => false,
        }
    }

    /// What the constant or static `def` is valued by, where that is what rustc evaluated.
    pub(in crate::resolve) fn evaluated_value(&self, def: LocalDefId) -> Option<Expression> {
        let evaluated = self.evaluated.borrow().get(&def)?.clone();
        self.evaluated_expression(&evaluated, self.tcx.def_span(def))
    }

    /// `evaluated` as the expression that makes it, written at `span`.
    fn evaluated_expression(
        &self,
        evaluated: &Evaluated<'tcx>,
        span: Span,
    ) -> Option<Expression> {
        let parts = |parts: &[Evaluated<'tcx>]| {
            parts
                .iter()
                .map(|part| self.evaluated_expression(part, span))
                .collect::<Option<Vec<_>>>()
        };
        let kind = match &evaluated.kind {
            EvaluatedKind::Literal(literal) => ExpressionKind::Literal(literal.clone()),
            EvaluatedKind::Static(def) => ExpressionKind::Static(self.symbol_of(*def)?),
            EvaluatedKind::Borrow(place) => ExpressionKind::Borrow {
                mutable: false,
                place: Box::new(self.evaluated_expression(place, span)?),
            },
            EvaluatedKind::Slice(elements) => {
                let borrowed = Expression {
                    ty: self.resolve_type(
                        Ty::new_imm_ref(self.tcx, self.tcx.lifetimes.re_erased, elements.ty),
                        span,
                    ),
                    kind: ExpressionKind::Borrow {
                        mutable: false,
                        place: Box::new(self.evaluated_expression(elements, span)?),
                    },
                    span: self.span(span),
                };
                ExpressionKind::Coerce {
                    kind: CoercionKind::Unsize,
                    operand: Box::new(borrowed),
                }
            }
            EvaluatedKind::Function(def) => {
                let item = Expression {
                    kind: ExpressionKind::Item(self.symbol_of(*def)?),
                    ty: self.resolve_type(
                        Ty::new_fn_def(
                            self.tcx,
                            *def,
                            ty::Binder::dummy(ty::GenericArgs::empty()),
                        ),
                        span,
                    ),
                    span: self.span(span),
                };
                ExpressionKind::Coerce {
                    kind: CoercionKind::ReifyFunctionPointer { worker: None },
                    operand: Box::new(item),
                }
            }
            EvaluatedKind::Tuple(fields) => ExpressionKind::Tuple(parts(fields)?),
            EvaluatedKind::Array(elements) => ExpressionKind::Array(parts(elements)?),
            EvaluatedKind::Adt {
                adt,
                arguments,
                variant,
                fields,
            } => ExpressionKind::Adt {
                symbol: self.symbol_of(*adt)?,
                variant: variant.as_usize(),
                destructor: None,
                fields: parts(fields)?.into_iter().enumerate().collect(),
                base: None,
                copied_base_fields: Vec::new(),
                bound_parts: Vec::new(),
                // A constant's value is of types that name no parameter.
                proofs: self.bound_proofs_in(
                    TypingEnv::fully_monomorphized(),
                    *adt,
                    *adt,
                    arguments,
                    span,
                ),
            },
            EvaluatedKind::Std {
                constructor,
                fields,
            } => ExpressionKind::StdAdt {
                constructor: *constructor,
                fields: parts(fields)?,
            },
        };
        Some(Expression {
            kind,
            ty: self.resolve_type(evaluated.ty, span),
            span: self.span(span),
        })
    }
}

/// Reads a value out of rustc's interpreter, part by part.
struct Reader<'read, 'tcx> {
    resolver: &'read Resolver<'tcx>,
    interpreter: &'read CompileTimeInterpCx<'tcx>,
}

impl<'tcx> Reader<'_, 'tcx> {
    fn read(&self, operand: &OpTy<'tcx>) -> Option<Evaluated<'tcx>> {
        let tcx = self.resolver.tcx;
        let ty = operand.layout.ty;
        let kind = match ty.kind() {
            TyKind::Bool | TyKind::Char | TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) => {
                let scalar = self.interpreter.read_scalar(operand).discard_err()?;
                EvaluatedKind::Literal(scalar_literal(scalar.try_to_scalar_int().ok()?, ty)?)
            }
            TyKind::Ref(_, pointee, mutability) if !mutability.is_mut() => {
                self.reference(operand, *pointee)?
            }
            TyKind::FnPtr(..) => self.function(operand)?,
            TyKind::Tuple(fields) => EvaluatedKind::Tuple(self.fields(operand, fields.len())?),
            TyKind::Array(..) => {
                let length = operand.len(self.interpreter).discard_err()?;
                EvaluatedKind::Array(
                    (0..length)
                        .map(|index| {
                            let element =
                                self.interpreter.project_index(operand, index).discard_err()?;
                            self.read(&element)
                        })
                        .collect::<Option<_>>()?,
                )
            }
            TyKind::Adt(adt, arguments) if !adt.is_union() && !adt.has_dtor(tcx) => {
                let (variant, operand) = if adt.is_enum() {
                    let variant = self.interpreter.read_discriminant(operand).discard_err()?;
                    let downcast = self
                        .interpreter
                        .project_downcast(operand, variant)
                        .discard_err()?;
                    (variant, downcast)
                } else {
                    (VariantIdx::ZERO, operand.clone())
                };
                let fields = self.fields(&operand, adt.variant(variant).fields.len())?;
                if self.resolver.is_user(adt.did()) {
                    EvaluatedKind::Adt {
                        adt: adt.did(),
                        arguments,
                        variant,
                        fields,
                    }
                } else {
                    let std_type = StdType::parse(&std_path(tcx, adt.did()))?;
                    EvaluatedKind::Std {
                        constructor: StdConstructor::parse(
                            std_type,
                            adt.variant(variant).name.as_str(),
                        )?,
                        fields,
                    }
                }
            }
            _ => return None,
        };
        Some(Evaluated { ty, kind })
    }

    /// A function pointer, to a function of the crate's that no trait declares, generic at
    /// nothing and handed no caller's location.
    fn function(&self, operand: &OpTy<'tcx>) -> Option<EvaluatedKind<'tcx>> {
        let tcx = self.resolver.tcx;
        let pointer = self.interpreter.read_pointer(operand).discard_err()?;
        let (provenance, offset) = pointer
            .into_pointer_or_addr()
            .ok()?
            .prov_and_relative_offset();
        let GlobalAlloc::Function { instance } = tcx.global_alloc(provenance.alloc_id()) else {
            return None;
        };
        let InstanceKind::Item(def) = instance.def else {
            return None;
        };
        let plain = offset == Size::ZERO
            && self.resolver.is_user(def)
            && matches!(tcx.def_kind(def), DefKind::Fn | DefKind::AssocFn)
            && tcx.trait_of_assoc(def).is_none()
            && instance.args.non_erasable_generics().next().is_none()
            && !instance.def.requires_caller_location(tcx);
        plain.then_some(EvaluatedKind::Function(def))
    }

    fn fields(&self, operand: &OpTy<'tcx>, count: usize) -> Option<Vec<Evaluated<'tcx>>> {
        (0..count)
            .map(|index| {
                let field = self
                    .interpreter
                    .project_field(operand, FieldIdx::from_usize(index))
                    .discard_err()?;
                self.read(&field)
            })
            .collect()
    }

    /// A shared reference to `pointee`: text as its literal, a slice as the borrow of an array
    /// of its elements, a static as its place, and other memory as the borrow of its value.
    fn reference(&self, operand: &OpTy<'tcx>, pointee: Ty<'tcx>) -> Option<EvaluatedKind<'tcx>> {
        let tcx = self.resolver.tcx;
        let place = self.interpreter.deref_pointer(operand).discard_err()?;
        Some(match pointee.kind() {
            TyKind::Str => EvaluatedKind::Literal(Literal::Str(
                self.interpreter.read_str(&place).discard_err()?.to_owned(),
            )),
            TyKind::Slice(element) => {
                let length = place.len(self.interpreter).discard_err()?;
                let elements = (0..length)
                    .map(|index| {
                        let element = self.interpreter.project_index(&place, index).discard_err()?;
                        self.read(&element.into())
                    })
                    .collect::<Option<_>>()?;
                EvaluatedKind::Slice(Box::new(Evaluated {
                    ty: Ty::new_array(tcx, *element, length),
                    kind: EvaluatedKind::Array(elements),
                }))
            }
            _ if pointee.is_sized(tcx, TypingEnv::fully_monomorphized()) => {
                let pointer = self.interpreter.read_pointer(operand).discard_err()?;
                let (provenance, offset) = pointer
                    .into_pointer_or_addr()
                    .ok()?
                    .prov_and_relative_offset();
                match tcx.global_alloc(provenance.alloc_id()) {
                    GlobalAlloc::Static(def)
                        if offset == Size::ZERO
                            && tcx.type_of(def).instantiate_identity().skip_normalization()
                                == pointee =>
                    {
                        EvaluatedKind::Static(def)
                    }
                    GlobalAlloc::Memory(_) => {
                        EvaluatedKind::Borrow(Box::new(self.read(&place.into())?))
                    }
                    GlobalAlloc::Static(_)
                    | GlobalAlloc::Function { .. }
                    | GlobalAlloc::VTable(..)
                    | GlobalAlloc::TypeId { .. } => return None,
                }
            }
            _ => return None,
        })
    }
}

/// Whether `def`, a body's owner, is a constant or a static, or a constant inside one's
/// initializer, which rustc evaluates as the crate is compiled.
fn evaluated_owner(
    tcx: ty::TyCtxt<'_>,
    def: LocalDefId,
) -> Option<LocalDefId> {
    let root = tcx.typeck_root_def_id(def.to_def_id()).as_local()?;
    let evaluated = matches!(
        tcx.def_kind(root),
        DefKind::Const | DefKind::AssocConst | DefKind::Static { .. }
    ) && matches!(
        tcx.def_kind(def),
        DefKind::Const
            | DefKind::AssocConst
            | DefKind::Static { .. }
            | DefKind::AnonConst
    );
    evaluated.then_some(root)
}
