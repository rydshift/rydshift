//! A field of a type generic over a callable, or that holds a `&mut` of a type parameter: the form
//! the type's declaration holds it in, and the one the code that makes or reads it does.

use std::borrow::Cow;

use rydshift_ir::call::Proof;
use rydshift_ir::generics::Generics;
use rydshift_ir::pattern::Pattern;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::VariantOf;
use crate::body::Lowering;
use crate::body::patterns::binds_in_place;
use crate::generics::callables::erased_by;
use crate::generics::crossed::GivenBack;
use crate::generics::crossed::lent_places::names_generic_place;
use crate::generics::handed::Callee;
use crate::generics::type_params;
use crate::swift::{Expression as SwiftExpression, Statement};

impl Lowering<'_, '_> {
    /// `values`, of `argument_types`, each made the form a type generic at `generics` holds the
    /// field declared as its one of `declared` in, at `type_arguments`.
    pub(super) fn fields_handed(
        &mut self,
        values: &mut [SwiftExpression],
        argument_types: &[&Type],
        (declared, generics, proofs): (Vec<Cow<'_, Type>>, &Generics, &[Proof]),
        type_arguments: &[Type],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        for ((value, argument), declared) in values.iter_mut().zip(argument_types).zip(&declared) {
            self.lend_generic_place(value, (argument, declared), span, out)?;
        }
        let callee = Callee {
            parent: None,
            own: generics,
            params: declared,
            lending: &[],
            output: &Type::Unit,
            folds: None,
            proofs,
            named_at: None,
            selected: None,
            self_ty: None,
            given: None,
        };
        self.handed_callables(values, argument_types, &callee, type_arguments, span, out)?;
        Some(())
    }

    /// `read`, the field `field` of the variant `variant` of a value of `base`, a type generic
    /// over a callable, as the code that reads it holds what it is: a field of one is held in the
    /// form the type's declaration erases it to, given back as a call gives back what it gives.
    pub(in crate::body) fn field_given_back(
        &mut self,
        read: SwiftExpression,
        variant: VariantOf,
        field: usize,
        base: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let given = self.field_given(variant, field, base, span, out)?;
        self.given_back(read, given, span, out)
    }

    /// How the field `field` of the variant `variant` of a value of `base` crosses from the form
    /// its type's declaration holds it in to the code that reads it: none where they are one.
    fn field_given(
        &mut self,
        variant: VariantOf,
        field: usize,
        base: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Option<GivenBack>> {
        let (Some(adt), Type::Adt(_, type_arguments, _)) = (
            self.module.context.index.adt(variant.symbol),
            base.peel_references(),
        ) else {
            return Some(None);
        };
        let (_, declared) = self.declared_variant(variant, span)?;
        let Some(declared_field) = declared.fields.get(field) else {
            self.module.error(
                span,
                "rydshift: a read of a field its variant does not declare",
            );
            return None;
        };
        let callee = Callee {
            parent: None,
            own: &adt.generics,
            params: Vec::new(),
            lending: &[],
            output: &declared_field.ty,
            folds: None,
            proofs: &[],
            named_at: None,
            selected: None,
            self_ty: None,
            given: None,
        };
        Some(
            self.handed_callables(&mut [], &[], &callee, type_arguments, span, out)?
                .given,
        )
    }

    /// `place`, the field `field` of the variant `variant` of a value of `base`, as the place of
    /// what it holds: where the type declares the field as a parameter it takes as a function and
    /// `base` instantiates at a type of the program's, the place the `Owning` it holds holds that
    /// value in; and where its declared type holds a `&mut` of a type parameter that the code
    /// here holds as an object, the place of what the field holds made that.
    pub(in crate::body) fn field_place(
        &mut self,
        place: SwiftExpression,
        variant: VariantOf,
        field: usize,
        base: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let (Some(adt), Type::Adt(_, type_arguments, _)) = (
            self.module.context.index.adt(variant.symbol),
            base.peel_references(),
        ) else {
            return Some(place);
        };
        let (_, declared) = self.declared_variant(variant, span)?;
        let Some(declared) = declared.fields.get(field).map(|declared| &declared.ty) else {
            return Some(place);
        };
        if names_generic_place(declared) {
            let mut made = Vec::new();
            return match self.field_given(variant, field, base, span, &mut made)? {
                Some(given) if made.is_empty() => self.given_place(place, &given, span),
                Some(_) => {
                    self.module.error(
                        span,
                        "rydshift: a field read as a place by code that makes values first",
                    );
                    None
                }
                None => Some(place),
            };
        }
        let Type::Parameter(param) = declared else {
            return Some(place);
        };
        // A `&mut` of a function the type holds as a function is kept beside it.
        let argument = type_params(&adt.generics)
            .position(|declared| declared.id == *param)
            .and_then(|position| type_arguments.get(position));
        if let Some(borrow) = argument
            && self.module.lent_function(borrow)
            && type_params(&adt.generics).any(|declared| {
                declared.id == *param && erased_by(declared, adt.generics.bounds.iter())
            })
        {
            let ty = self.ty(borrow, span)?;
            return Some(
                place
                    .member("programPlace")
                    .call(vec![SwiftExpression::Metatype(ty)])
                    .member("value"),
            );
        }
        let programs = self.module.program_callables(
            None,
            &adt.generics,
            (type_arguments, None),
            &[],
            span,
        )?;
        let Some(program) = programs.iter().find(|program| program.param == *param) else {
            return Some(place);
        };
        let ty = self.ty(&program.program, span)?;
        Some(
            place
                .member("programPlace")
                .call(vec![SwiftExpression::Metatype(ty)])
                .member("value"),
        )
    }

    /// The field `index`, declared as `declared`, of a value of `base`, which a match holds
    /// against `pattern`: the value where nothing writes the field itself, and its place where the
    /// pattern borrows it.
    pub(super) fn matched_field(
        &mut self,
        member: SwiftExpression,
        variant: VariantOf,
        (index, declared, pattern): (usize, &Type, &Pattern),
        base: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if names_generic_place(declared) && !binds_in_place(pattern, &|_| true) {
            let mut made = Vec::new();
            let read =
                self.field_given_back(member.clone(), variant, index, base, span, &mut made)?;
            if made.is_empty() {
                return Some(read);
            }
        }
        self.field_place(member, variant, index, base, span)
    }
}
