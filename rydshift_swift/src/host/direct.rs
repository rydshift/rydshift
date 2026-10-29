//! A type of the crate's that conforms to a protocol of Swift's itself, as Swift's own types do:
//! an extension of the type that conforms to the protocol, where the impl's bounds by protocols of
//! Swift's hold, with a member for each requirement the impl writes, which calls the impl's method
//! on the value. Generic code is bounded by the protocol and handed no witness of it, so the
//! trait has no protocol of its own.

use rydshift_ir::call::TraitId;
use rydshift_ir::host::swift::conformance::SwiftConformance;
use rydshift_ir::item::{Code, Impl};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::requirement::Conformer;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::generics::Witnesses;
use crate::items::Placed;
use crate::runtime::Runtime;
use crate::swift::{Declaration, Expression, Relation, Type as SwiftType};
use crate::types::parameter;

impl<'ir> SwiftCodegen<'ir> {
    /// The extension that makes the type of `implementation`, an impl of a trait that stands for
    /// `conformance`'s protocol, conform to the protocol.
    pub(crate) fn direct_conformance(
        &self,
        implementation: &'ir Impl,
        conformance: &'ir SwiftConformance,
        place: SpanId,
    ) -> Option<Placed> {
        let Type::Adt(symbol, arguments) = &implementation.self_ty else {
            return self.unsupported(
                Some(place),
                "a conformance of a type that is not the crate's",
            );
        };
        // An extension of a generic type is of the type's own parameters, in their order.
        let Some(adt) = self.context.index.adt(*symbol) else {
            self.error(place, "rydshift: an impl of a type the crate does not have");
            return None;
        };
        let own = arguments.len() == adt.generics.params.len()
            && implementation.generics.params.len() == arguments.len()
            && adt.generics.params.iter().zip(arguments).all(|(declared, given)| {
                matches!(given, Type::Parameter(id) if parameter(id) == parameter(&declared.id))
            });
        if !own {
            return self.unsupported(
                Some(place),
                "a conformance of a type at other than its own parameters",
            );
        }
        let mut witnesses = Witnesses::default();
        self.bound_witnesses(&implementation.generics, 0, place, &mut witnesses)?;
        // An extension's conformance is bounded by protocols of Swift's and handed no witness of
        // a trait of Rust's but `Copy`'s, which copies as Swift copies a value: its witness is the
        // runtime's `Copied`, which is the `Clone` of a `Copy` type too, as Rust's standard
        // library copies where it clones one.
        let copied =
            |ty: &Type| {
                implementation.generics.bounds.iter().any(|bound| {
                    bound.trait_id == TraitId::Std(StdTrait::Copy) && bound.self_ty == *ty
                })
            };
        let mut handed = Vec::new();
        for bound in &implementation.generics.bounds {
            if !self.witnessed(bound.trait_id) {
                continue;
            }
            let plain = match bound.trait_id {
                TraitId::Std(StdTrait::Copy | StdTrait::Clone) => copied(&bound.self_ty),
                TraitId::Std(_) | TraitId::User(_) => false,
            };
            if !plain {
                return self.unsupported(
                    Some(place),
                    "a conformance to a protocol of Swift's under a bound by a trait of Rust's but `Copy`",
                );
            }
            handed.push(Runtime::Copied.ty(vec![self.swift_type(&bound.self_ty, Some(place))?]));
        }
        let Some(path) = self
            .context
            .index
            .type_path(self.context.krate, &implementation.self_ty)
        else {
            self.error(
                place,
                "rydshift: a conformance of a type the Swift back end cannot name",
            );
            return None;
        };
        let Some(witness_path) = self
            .context
            .index
            .witness(self.context.krate, implementation.symbol)
        else {
            self.error(place, "rydshift: a trait impl the crate does not have");
            return None;
        };
        let mut witness_arguments = Vec::new();
        for argument in arguments {
            witness_arguments.push(self.swift_type(argument, Some(place))?);
        }
        witness_arguments.extend(handed);
        let conformer = Conformer {
            witness: SwiftType::Named {
                path: witness_path,
                arguments: witness_arguments,
            },
            value: Expression::SelfValue,
            builder: conformance.builder.as_ref(),
        };
        let mut members = Vec::new();
        for function in &implementation.functions {
            let Some(requirement) = self.requirement_of(function, conformance) else {
                self.error(
                    place,
                    "rydshift: a method of a conformance that is no requirement of its protocol",
                );
                return None;
            };
            let Code::Body { params, body } = &function.code else {
                return self.unsupported(Some(place), "an island function");
            };
            let mut lowering = Lowering::new(self, body, function.symbol);
            members.push(lowering.requirement_member(
                function,
                params,
                requirement,
                &conformer,
                place,
            )?);
        }
        Some(Placed::FileScope(Declaration::Conformance {
            path,
            protocol: self.framework_type(&conformance.protocol, Some(place))?,
            // What the witnesses' types are is the static members' own: the extension is bounded by
            // the conformances alone.
            requirements: witnesses
                .requirements
                .into_iter()
                .filter(|requirement| matches!(requirement.relation, Relation::Conforms))
                .collect(),
            members,
        }))
    }
}
