//! `mem::zeroed` and `MaybeUninit::zeroed`: the value of which every byte is zero, built field by
//! field as the type's layout reads those bytes. A type with no such value, as one that holds a
//! reference, gives a `MaybeUninit` that holds nothing, which no code may read. A zero-sized
//! type's one value is that value too.

use rustc_abi::{TagEncoding, VariantIdx, Variants};
use rustc_middle::ty::{AdtDef, GenericArgsRef, Ty, TyKind, TypeVisitableExt, Unnormalized};
use rustc_span::Span;
use rydshift_ir::call::Call;
use rydshift_ir::constructor::StdConstructor;
use rydshift_ir::expression::{Expression, ExpressionKind, Literal, RepeatedValue};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::mem::MemFunction;
use rydshift_ir::types::ArrayLength;

use super::super::body::BodyResolver;
use super::super::expr::aggregate::made_by_call;
use super::super::paths::std_path;
use super::site::CallSite;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// What the call of `zeroed` at `site` gives.
    pub(super) fn zeroed_value(&mut self, site: &CallSite<'tcx>) -> Expression {
        if site.output.has_param() {
            return self.unsupported_call(site, "the zeroed value of a type parameter");
        }
        if let Some(zero) = self.zero(site.output, site.span) {
            return zero;
        }
        self.unsupported_call(site, &format!("the zeroed value of `{}`", site.output))
    }

    /// The value of `ty` of which every byte is zero, where it has one, made at `span`.
    pub(in crate::resolve) fn zero(&mut self, ty: Ty<'tcx>, span: Span) -> Option<Expression> {
        let tcx = self.resolver.tcx;
        let made = |kind: ExpressionKind, resolver: &Self| Expression {
            kind,
            ty: resolver.ty(ty, span),
            span: resolver.resolver.span(span),
        };
        let call = |function: MemFunction, arguments: Vec<Expression>| ExpressionKind::Call {
            call: Call::std(StdItem::Mem(function)),
            arguments,
        };
        let kind = match ty.kind() {
            TyKind::Bool => ExpressionKind::Literal(Literal::Bool(false)),
            TyKind::Char => ExpressionKind::Literal(Literal::Char('\0')),
            TyKind::Int(_) | TyKind::Uint(_) => ExpressionKind::Literal(Literal::Int {
                magnitude: 0,
                negative: false,
            }),
            TyKind::Float(_) => ExpressionKind::Literal(Literal::Float(0.0)),
            TyKind::Tuple(fields) if fields.is_empty() => ExpressionKind::Literal(Literal::Unit),
            TyKind::Tuple(fields) => ExpressionKind::Tuple(
                fields
                    .iter()
                    .map(|field| self.zero(field, span))
                    .collect::<Option<_>>()?,
            ),
            TyKind::Array(element, length) => match length.try_to_target_usize(tcx)? {
                // An empty array has no element to make, whatever its elements are.
                0 => ExpressionKind::Array(Vec::new()),
                count => ExpressionKind::Repeat {
                    value: Box::new(self.zero(*element, span)?),
                    length: ArrayLength::Constant(count),
                    bound_parts: Vec::new(),
                    each: RepeatedValue::Evaluated,
                },
            },
            TyKind::RawPtr(pointee, _) if pointee.is_sized(tcx, self.typing_env) => {
                call(MemFunction::PointerNull, Vec::new())
            }
            TyKind::Adt(adt, arguments) => {
                if tcx.lang_items().maybe_uninit() == Some(adt.did()) {
                    let held = arguments.type_at(0);
                    match self.zero(held, span) {
                        Some(value) => call(MemFunction::MaybeUninitNew, vec![value]),
                        None => call(MemFunction::MaybeUninitUninit, Vec::new()),
                    }
                } else if adt.is_manually_drop() {
                    let value = self.zero(arguments.type_at(0), span)?;
                    call(MemFunction::ManuallyDrop, vec![value])
                } else {
                    self.zero_adt(ty, *adt, arguments, span)?
                }
            }
            _ => return None,
        };
        Some(made(kind, self))
    }

    /// The zero value of a struct or an enum.
    fn zero_adt(
        &mut self,
        ty: Ty<'tcx>,
        adt: AdtDef<'tcx>,
        arguments: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Option<ExpressionKind> {
        let tcx = self.resolver.tcx;
        if adt.is_union() {
            return None;
        }
        let index = self.zero_variant(ty)?;
        let variant = adt.variants().get(index)?;
        let mut fields = Vec::with_capacity(variant.fields.len());
        let std_type = (!self.resolver.is_user(adt.did()))
            .then(|| StdType::parse(&std_path(tcx, adt.did())))
            .flatten();
        let constructor = std_type.and_then(|std_type| {
            StdConstructor::parse(std_type, variant.name.as_str())
                .map(Err)
                .or_else(|| made_by_call(std_type).map(Ok))
        });
        if constructor.is_none() && !self.resolver.is_user(adt.did()) {
            return None;
        }
        for field in &variant.fields {
            let field_ty = tcx
                .try_normalize_erasing_regions(
                    self.typing_env,
                    Unnormalized::new_wip(field.ty(tcx, arguments).skip_norm_wip()),
                )
                .ok()?;
            fields.push(self.zero(field_ty, span)?);
        }
        Some(match constructor {
            Some(Ok(item)) => ExpressionKind::Call {
                call: Call::std(item),
                arguments: fields,
            },
            Some(Err(constructor)) => ExpressionKind::StdAdt {
                constructor,
                fields,
            },
            None => ExpressionKind::Adt {
                symbol: self.resolver.symbol_of(adt.did())?,
                variant: index.as_usize(),
                destructor: self.destructor(adt.did(), arguments, span),
                fields: fields.into_iter().enumerate().collect(),
                base: None,
                copied_base_fields: Vec::new(),
                bound_parts: Vec::new(),
                proofs: self.call_proofs(adt.did(), arguments, span),
            },
        })
    }

    /// The variant of `ty` whose tag is zero.
    fn zero_variant(&self, ty: Ty<'tcx>) -> Option<VariantIdx> {
        let tcx = self.resolver.tcx;
        let erased = tcx.erase_and_anonymize_regions(ty);
        let layout = tcx.layout_of(self.typing_env.as_query_input(erased)).ok()?;
        let (tag, encoding) = match &layout.variants {
            Variants::Empty => return None,
            Variants::Single { index } => return Some(*index),
            Variants::Multiple {
                tag, tag_encoding, ..
            } => (tag, tag_encoding),
        };
        let TagEncoding::Niche {
            untagged_variant,
            niche_variants,
            niche_start,
        } = encoding
        else {
            let TyKind::Adt(adt, _) = ty.kind() else {
                return None;
            };
            return adt
                .discriminants(tcx)
                .find(|(_, discriminant)| discriminant.val == 0)
                .map(|(index, _)| index);
        };
        // The variant the tag's bytes, zero, are the niche of.
        let relative = tag.size(&tcx).truncate(0_u128.wrapping_sub(*niche_start));
        let start = niche_variants.start.as_u32();
        let found = u32::try_from(relative)
            .ok()
            .and_then(|relative| relative.checked_add(start))
            .filter(|index| *index <= niche_variants.last.as_u32());
        Some(found.map_or(*untagged_variant, VariantIdx::from_u32))
    }
}
