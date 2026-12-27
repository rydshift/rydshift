//! A place a call hands `inout` whose value the callee holds otherwise: a temporary of the
//! callee's type, made of the place and crossed back to it as the call ends.

use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::adapters::stepped_range;
use super::{Instantiation, Toward};
use crate::body::Lowering;
use crate::calls::passed::Deferred;
use crate::swift::{Expression as SwiftExpression, Function, Statement, Type as SwiftType};
use crate::types::mutable_reference_is_object;

/// The declaration of the variable `name` among `out` made a constant.
pub(crate) fn constant(name: &str, out: &mut [Statement]) {
    for statement in out.iter_mut().rev() {
        if let Statement::Var {
            name: declared,
            ty,
            value,
        } = statement
            && declared == name
        {
            *statement = Statement::Let {
                name: declared.clone(),
                ty: ty.take(),
                value: value.take(),
            };
            return;
        }
    }
}

impl Lowering<'_, '_> {
    /// The temporary of the callee's type a call hands `inout` for `place`, of `declared`, a type
    /// the caller holds otherwise: made of the place crossed to the callee, and crossed back to
    /// the place on every exit from the call.
    pub(in crate::generics) fn crossed_inout(
        &mut self,
        place: SwiftExpression,
        declared: &Type,
        instantiation: &Instantiation,
        span: SpanId,
        (out, deferred): (&mut [Statement], &mut Vec<Deferred>),
    ) -> Option<SwiftExpression> {
        // A range of what the runtime steps is lent as its ends, which the caller's iterator, an
        // object it changes in place, takes back as the call ends.
        if stepped_range(declared, instantiation).is_some() {
            if let SwiftExpression::Name(name) = &place
                && self.passed_objects.contains(name)
            {
                constant(name, out);
            }
            let temporary = self.fresh("crossed");
            deferred.push(Deferred {
                made: vec![Statement::Var {
                    name: temporary.clone(),
                    ty: None,
                    value: Some(place.clone().member("valued").call(Vec::new())),
                }],
                written: vec![Statement::Expression(
                    place
                        .member("assignValued")
                        .call(vec![SwiftExpression::name(&temporary)]),
                )],
            });
            return Some(SwiftExpression::InOut(Box::new(SwiftExpression::name(
                &temporary,
            ))));
        }
        // A mutable slice is a view of the caller's elements, which writes through to them.
        if let Type::Slice(element) = declared {
            // The variable the slice was to be handed in is read, never written, where the view
            // is handed in its place.
            if let SwiftExpression::Name(name) = &place {
                constant(name, out);
            }
            let view = self.crossed_placed(place, element, instantiation, Toward::Callee, span)?;
            let temporary = self.fresh("viewed");
            deferred.push(Deferred {
                made: vec![Statement::Var {
                    name: temporary.clone(),
                    ty: None,
                    value: Some(view),
                }],
                written: Vec::new(),
            });
            return Some(SwiftExpression::InOut(Box::new(SwiftExpression::name(
                &temporary,
            ))));
        }
        let mut made = Vec::new();
        let read = self.crossed(
            place.clone(),
            declared,
            instantiation,
            Toward::Callee,
            span,
            &mut made,
        )?;
        let temporary = self.fresh("crossed");
        let ty = self.module.callee_type(declared, instantiation, span)?;
        let mut written = Vec::new();
        // A `&mut` of a box of a function is the box, which takes in place what the callee
        // writes, where it writes anything.
        if mutable_reference_is_object(&instantiation.instantiated(declared)) {
            // The variable a call hands an object in is a constant where it hands the temporary.
            if let SwiftExpression::Name(name) = &place
                && self.passed_objects.contains(name)
            {
                constant(name, out);
            }
            let initial = self.fresh("initial");
            made.push(Statement::Let {
                name: initial.clone(),
                ty: Some(ty.clone()),
                value: Some(read),
            });
            made.push(Statement::Var {
                name: temporary.clone(),
                ty: Some(ty),
                value: Some(SwiftExpression::name(&initial)),
            });
            let mut assigned = Vec::new();
            let assignment = self.assigned_object(
                place,
                SwiftExpression::name(&temporary),
                declared,
                instantiation,
                span,
                &mut assigned,
            )?;
            assigned.push(assignment);
            written.push(Statement::If {
                condition: SwiftExpression::Binary {
                    operator: "!==",
                    lhs: Box::new(SwiftExpression::name(&temporary)),
                    rhs: Box::new(SwiftExpression::name(&initial)),
                },
                then: assigned,
                otherwise: None,
            });
        } else {
            made.push(Statement::Var {
                name: temporary.clone(),
                ty: Some(ty),
                value: Some(read),
            });
            let back = self.crossed(
                SwiftExpression::name(&temporary),
                declared,
                instantiation,
                Toward::Caller,
                span,
                &mut written,
            )?;
            written.push(Statement::Assign {
                target: place,
                value: back,
            });
        }
        // Swift's compiler crashes on a closure made in a `defer`: what writes the place back,
        // which makes the closures it crosses, is made before it, as a local function, which
        // reads an `inout` place without escaping it as a closure held in a constant would.
        let back = self.fresh("written_back");
        made.push(Statement::Local(Function {
            name: back.clone(),
            is_static: false,
            generics: Vec::new(),
            params: Vec::new(),
            throws: None,
            output: SwiftType::unit(),
            requirements: Vec::new(),
            body: Some(written),
        }));
        deferred.push(Deferred {
            made,
            written: vec![Statement::Expression(
                SwiftExpression::name(&back).call(Vec::new()),
            )],
        });
        Some(SwiftExpression::InOut(Box::new(SwiftExpression::name(
            &temporary,
        ))))
    }
}
