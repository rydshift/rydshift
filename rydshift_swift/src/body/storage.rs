//! Places raw pointers point at while they are assigned (`rydshift_ir::places::Storage`). A pointer
//! to what Swift holds by value is the `MutRef` of its place, which reads whatever the place holds.
//! One to an object of the runtime's is that object, which stays in the place and takes what is
//! assigned, and what moves out of the place is an object of its own.

use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::places::{Storage, StorageStep};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::Lowering;
use super::adts::standard::std_field_member;
use crate::swift::{Expression as SwiftExpression, Literal, Statement, Type as SwiftType};
use crate::types::mutable_reference_is_object;

/// What is done where both of two values hold an object of the runtime's in the same part.
type Kept = fn(&SwiftExpression, &SwiftExpression) -> Vec<Statement>;

/// `held` takes what `given` holds.
fn taken(held: &SwiftExpression, given: SwiftExpression) -> SwiftExpression {
    held.clone().member("replace").call_labelled("with", given)
}

/// Whether a place `storage` is kept of, or a part of it, holds an object of the runtime's.
fn keeps_object(storage: &Storage) -> bool {
    mutable_reference_is_object(&storage.ty)
        || storage.parts.iter().any(|(_, part)| keeps_object(part))
}

impl<'ir> Lowering<'ir, '_> {
    /// What stays of the place `target`, where it holds an object of the runtime's.
    pub(super) fn kept_storage(&self, target: &Expression) -> Option<&'ir Storage> {
        self.body
            .storage_at(target)
            .filter(|storage| keeps_object(storage))
    }

    /// What `visit` does with each object of the runtime's in the parts of `first` and `second`
    /// that `storage` names.
    fn each_kept(
        &mut self,
        storage: &Storage,
        (first, second): (&SwiftExpression, &SwiftExpression),
        span: SpanId,
        visit: Kept,
    ) -> Option<Vec<Statement>> {
        if mutable_reference_is_object(&storage.ty) {
            return Some(visit(first, second));
        }
        let mut statements = Vec::new();
        for (step, part) in &storage.parts {
            let member = match step {
                StorageStep::Element => {
                    let index = self.fresh("index");
                    let element = |base: &SwiftExpression| SwiftExpression::Subscript {
                        base: Box::new(base.clone()),
                        index: Box::new(SwiftExpression::name(&index)),
                    };
                    let body =
                        self.each_kept(part, (&element(first), &element(second)), span, visit)?;
                    if !body.is_empty() {
                        statements.push(Statement::ForIn {
                            label: None,
                            name: index,
                            ty: SwiftType::named("Swift", &["Int"]),
                            sequence: second.clone().member("indices"),
                            body,
                        });
                    }
                    continue;
                }
                StorageStep::Field(index) => Some(match &storage.ty {
                    Type::Adt(symbol, ..) => self.field_member(*symbol, 0, *index, span)?,
                    _ => index.to_string(),
                }),
                StorageStep::StdField(field) => std_field_member(*field).map(str::to_owned),
            };
            let of = |base: &SwiftExpression| match &member {
                Some(member) => base.clone().member(member),
                None => base.clone(),
            };
            statements.extend(self.each_kept(part, (&of(first), &of(second)), span, visit)?);
        }
        Some(statements)
    }

    /// `value`, a name or a part of one, moved out of a place `storage` is kept of.
    pub(super) fn relocated(
        &mut self,
        value: SwiftExpression,
        ty: &Type,
        storage: &Storage,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        // What a box holds moves out of the box, which stays.
        if *ty != storage.ty || !keeps_object(storage) {
            return Some(value);
        }
        if mutable_reference_is_object(ty) {
            return Some(taken(&value, value.clone()));
        }
        let own = self.fresh("own");
        let held = SwiftExpression::name(&own);
        let mut body = vec![Statement::Var {
            name: own,
            ty: None,
            value: Some(value),
        }];
        body.extend(self.each_kept(storage, (&held, &held), span, |place, _| {
            vec![Statement::Assign {
                target: place.clone(),
                value: taken(place, place.clone()),
            }]
        })?);
        body.push(Statement::Return(Some(held)));
        Some(
            SwiftExpression::Closure {
                params: Vec::new(),
                throws: None,
                output: self.ty(ty, span)?,
                body,
            }
            .call(Vec::new()),
        )
    }

    /// The Swift name of the local `target` is where it was declared without its value: the
    /// optional that holds it, which an assignment gives it whole.
    pub(super) fn unset_local(&self, target: &Expression) -> Option<SwiftExpression> {
        let ExpressionKind::Local(local) = &target.kind else {
            return None;
        };
        self.locals
            .get(local)
            .filter(|name| self.unset.contains(*name))
            .map(|name| SwiftExpression::Name(name.clone()))
    }

    /// Stores `value`, which is settled, in `place`, which is `target`, whose objects stay as
    /// `storage` says.
    pub(super) fn store_kept(
        &mut self,
        target: &Expression,
        (place, value): (SwiftExpression, SwiftExpression),
        storage: &Storage,
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        let unset = self.unset_local(target);
        let whole = mutable_reference_is_object(&storage.ty);
        let held = match &unset {
            Some(_) => SwiftExpression::Name(self.fresh("kept")),
            None => place.clone(),
        };
        let mut statements = Vec::new();
        let given = if whole {
            value
        } else {
            let new = self.fresh("new");
            statements.push(Statement::Var {
                name: new.clone(),
                ty: Some(self.ty(&target.ty, span)?),
                value: Some(value),
            });
            SwiftExpression::Name(new)
        };
        let mut keeping = self.each_kept(storage, (&held, &given), span, |held, given| {
            vec![
                Statement::Assign {
                    target: SwiftExpression::name("_"),
                    value: taken(held, given.clone()),
                },
                Statement::Assign {
                    target: given.clone(),
                    value: held.clone(),
                },
            ]
        })?;
        if whole {
            // The object is in the place already.
            keeping.truncate(1);
        }
        let Some(unset) = unset else {
            statements.extend(keeping);
            if !whole {
                statements.push(Statement::Assign {
                    target: place,
                    value: given,
                });
            }
            return Some(statements);
        };
        // A local that holds nothing yet has no object to keep.
        let SwiftExpression::Name(kept) = held else {
            return None;
        };
        statements.push(Statement::IfCase {
            case: "some".to_owned(),
            bindings: vec![Some(kept)],
            value: unset.clone(),
            then: keeping,
        });
        statements.push(if whole {
            Statement::If {
                condition: SwiftExpression::Binary {
                    operator: "==",
                    lhs: Box::new(unset.clone()),
                    rhs: Box::new(SwiftExpression::Literal(Literal::Nil)),
                },
                then: vec![Statement::Assign {
                    target: unset,
                    value: given,
                }],
                otherwise: None,
            }
        } else {
            Statement::Assign {
                target: unset,
                value: given,
            }
        });
        Some(statements)
    }
}
