//! How a value of a type the crate declares for the platform crosses: a dictionary, an
//! enumeration, a union, and a value beside the token that proves the scope takes it.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgsRef, Ty, TyKind};
use rustc_span::Span;
use rydshift_ir::host::TokenShape;
use rydshift_ir::host::web::{Conversion, DictionaryMember, EnumerationValue, UnionVariant};
use rydshift_ir::std_item::StdType;

use crate::resolve::Resolver;
use crate::resolve::host::attribute::{HostItem, WebItem};
use crate::resolve::paths::std_path;

impl<'tcx> Resolver<'tcx> {
    pub(super) fn host_adt_conversion(
        &self,
        item: HostItem,
        did: DefId,
        args: GenericArgsRef<'tcx>,
        ty: Ty<'tcx>,
        span: Span,
        within: &mut Vec<DefId>,
    ) -> Option<Conversion> {
        match item {
            HostItem::Web(WebItem::Type(_)) => Some(Conversion::Same),
            HostItem::Web(WebItem::Token) => Some(Conversion::Token),
            HostItem::Rejected => None,
            HostItem::Web(WebItem::Dictionary) => self.dictionary(did, args, span, within),
            HostItem::Web(WebItem::Enumeration) => self.enumeration(did, args),
            HostItem::Web(WebItem::Union) => self.union(did, args, span, within),
            HostItem::Web(WebItem::Detected) => self.detected(did, args, span, within),
            HostItem::Web(WebItem::Arguments) => self.arguments(did, args, span, within),
            HostItem::Web(WebItem::Exceptions) | HostItem::Web(WebItem::Exception(_)) => {
                self.error(
                    span,
                    "rydshift: an exception crosses only as what a binding that throws gives",
                );
                None
            }
            HostItem::Web(WebItem::Member(_))
            | HostItem::Web(WebItem::Value(_))
            | HostItem::Web(WebItem::Test(_))
            | HostItem::Web(WebItem::Handles)
            | HostItem::Web(WebItem::Binding(_))
            | HostItem::Apple(_) => self.crosses_not(ty, span),
        }
    }

    fn dictionary(
        &self,
        did: DefId,
        args: GenericArgsRef<'tcx>,
        span: Span,
        within: &mut Vec<DefId>,
    ) -> Option<Conversion> {
        let adt = self.symbol_of(did)?;
        let mut members = Vec::new();
        for (field, definition) in self.tcx.adt_def(did).all_fields().enumerate() {
            let read = self.host_item(definition.did);
            if matches!(read, Some(HostItem::Rejected)) {
                return None;
            }
            let Some(HostItem::Web(WebItem::Member(name))) = read else {
                self.error(
                    self.tcx.def_span(definition.did),
                    "rydshift: a field of a dictionary names its member: `rydshift_tool::web(member = \"..\")`",
                );
                return None;
            };
            let field_ty = self.normalized(definition.ty(self.tcx, args).skip_normalization());
            // An `Option` field is a member left out where it is `None`; what it holds may
            // itself be `Option`, a member whose value is `null`.
            let (held, optional) = match self.option_payload(field_ty) {
                Some(held) => (held, true),
                None => (field_ty, false),
            };
            let conversion = self.converted(held, span, within)?;
            members.push(DictionaryMember {
                field,
                name,
                conversion,
                optional,
            });
        }
        Some(Conversion::Dictionary { adt, members })
    }

    /// An enum of the platform's strings: a variant holds nothing, or the token of a feature
    /// where only some engines take its string.
    fn enumeration(&self, did: DefId, args: GenericArgsRef<'tcx>) -> Option<Conversion> {
        let adt = self.symbol_of(did)?;
        let mut values = Vec::new();
        for variant in self.tcx.adt_def(did).variants() {
            let value = match self.host_item(variant.def_id) {
                Some(HostItem::Web(WebItem::Value(value))) => value,
                Some(HostItem::Rejected) => return None,
                _ => {
                    self.error(
                        self.tcx.def_span(variant.def_id),
                        "rydshift: a variant of an enumeration names its string: `rydshift_tool::web(value = \"..\")`",
                    );
                    return None;
                }
            };
            let token = match variant.fields.raw.as_slice() {
                [] => None,
                [field] => {
                    let held = self.normalized(field.ty(self.tcx, args).skip_normalization());
                    Some(self.token_shape(held, self.tcx.def_span(variant.def_id))?)
                }
                _ => {
                    self.error(
                        self.tcx.def_span(variant.def_id),
                        "rydshift: a variant of an enumeration holds nothing, or the token of the feature its string is",
                    );
                    return None;
                }
            };
            values.push(EnumerationValue { value, token });
        }
        Some(Conversion::Enumeration { adt, values })
    }

    fn union(
        &self,
        did: DefId,
        args: GenericArgsRef<'tcx>,
        span: Span,
        within: &mut Vec<DefId>,
    ) -> Option<Conversion> {
        let adt = self.symbol_of(did)?;
        let mut variants = Vec::new();
        for variant in self.tcx.adt_def(did).variants() {
            let test = match self.host_item(variant.def_id) {
                Some(HostItem::Web(WebItem::Test(test))) => Some(test),
                Some(HostItem::Rejected) => return None,
                None => None,
                Some(_) => {
                    self.error(
                        self.tcx.def_span(variant.def_id),
                        "rydshift: a variant of a union says how it is told: `rydshift_tool::web(instance_of = \"..\")` or `type_of`",
                    );
                    return None;
                }
            };
            let [field] = variant.fields.raw.as_slice() else {
                self.error(
                    self.tcx.def_span(variant.def_id),
                    "rydshift: a variant of a union holds one value",
                );
                return None;
            };
            let field_ty = self.normalized(field.ty(self.tcx, args).skip_normalization());
            variants.push(UnionVariant {
                test,
                conversion: self.converted(field_ty, span, within)?,
            });
        }
        Some(Conversion::Union { adt, variants })
    }

    /// A value beside the token proving the scope takes it: the struct's first field is the
    /// token, its second the value.
    fn detected(
        &self,
        did: DefId,
        args: GenericArgsRef<'tcx>,
        span: Span,
        within: &mut Vec<DefId>,
    ) -> Option<Conversion> {
        let adt = self.symbol_of(did)?;
        let fields: Vec<Ty<'tcx>> = self
            .tcx
            .adt_def(did)
            .all_fields()
            .map(|field| self.normalized(field.ty(self.tcx, args).skip_normalization()))
            .collect();
        let [token, value] = fields.as_slice() else {
            self.error(
                self.tcx.def_span(did),
                "rydshift: a detected value is a struct of the feature's token and the value",
            );
            return None;
        };
        Some(Conversion::Detected {
            adt,
            token: self.token_shape(*token, span)?,
            value: Box::new(self.converted(*value, span, within)?),
        })
    }

    /// An operation's arguments: each field of the struct, in order.
    fn arguments(
        &self,
        did: DefId,
        args: GenericArgsRef<'tcx>,
        span: Span,
        within: &mut Vec<DefId>,
    ) -> Option<Conversion> {
        let adt = self.symbol_of(did)?;
        let mut fields = Vec::new();
        for field in self.tcx.adt_def(did).all_fields() {
            let ty = self.normalized(field.ty(self.tcx, args).skip_normalization());
            fields.push(self.converted(ty, span, within)?);
        }
        Some(Conversion::Arguments { adt, fields })
    }

    /// The token `ty` is, which the platform giving what it proves makes.
    fn token_shape(&self, ty: Ty<'tcx>, span: Span) -> Option<TokenShape> {
        if let TyKind::Adt(adt, _) = ty.kind()
            && matches!(
                self.host_item(adt.did()),
                Some(HostItem::Web(WebItem::Token))
            )
        {
            return Some(TokenShape {
                adt: self.symbol_of(adt.did())?,
                fields: adt.all_fields().count(),
            });
        }
        self.error(span, format!("rydshift: `{ty}` is not a feature's token"));
        None
    }

    /// `T` of `Option<T>`.
    pub(super) fn option_payload(&self, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
        let TyKind::Adt(adt, args) = ty.kind() else {
            return None;
        };
        (StdType::parse(&std_path(self.tcx, adt.did())) == Some(StdType::Option))
            .then(|| args.types().next())
            .flatten()
    }
}
