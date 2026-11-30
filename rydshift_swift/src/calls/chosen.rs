//! `Ord::max`, `min` and `clamp` of values with a destructor: an impl's own method drops what it
//! does not give back, and the default is written out where it is called, dropping what it does
//! not choose once it has chosen, and every value as a comparison panics, the last first. An impl
//! generic code is handed is asked the runtime's `maxDropping` and its kin, which drop as either
//! does.

use rydshift_ir::call::{Call, Proof, ProofSource};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_sites::LibrarySite;
use rydshift_ir::symbol::{CallerLocation, SpanId, StdPanicSite};
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::body::locations::std_location;
use crate::calls::proof_of;
use crate::drops::drop_each;
use crate::runtime::Runtime;
use crate::runtime::thrown::panic_type;
use crate::swift::{
    Argument, Catch, Expression as SwiftExpression, Literal, Statement, Type as SwiftType,
};
use rydshift_ir::located::handed_location;

/// Which of the three a call is.
#[derive(Clone, Copy)]
pub(super) enum Choice {
    Max,
    Min,
    Clamp,
}

impl Choice {
    /// The method of `Ord` it is, as its witness names it.
    fn method(self) -> &'static str {
        match self {
            Choice::Max => "max",
            Choice::Min => "min",
            Choice::Clamp => "clamp",
        }
    }

    /// The form of it the runtime's `OrdWitness` declares for values with glue, handed the glue.
    fn dropping(self) -> &'static str {
        match self {
            Choice::Max => "maxDropping",
            Choice::Min => "minDropping",
            Choice::Clamp => "clampDropping",
        }
    }
}

/// A `let` of `name`, of `ty`, given its value later.
fn declared(name: &str, ty: SwiftType) -> Statement {
    Statement::Let {
        name: name.to_owned(),
        ty: Some(ty),
        value: None,
    }
}

/// `target = value`.
fn assigned(target: &str, value: SwiftExpression) -> Statement {
    Statement::Assign {
        target: SwiftExpression::name(target),
        value,
    }
}

/// What a call of a method of `Ord` reports where it is handed other than the values it takes.
const OTHER_VALUES: &str = "rydshift: a method of `Ord` with other than the values it takes";

/// What the default of a method of `Ord` is written of: the type of what it compares, the witness
/// of `PartialOrd` its comparisons are asked of, and the values, the receiver first.
struct Defaulted<'held> {
    ty: &'held Type,
    comparing: SwiftExpression,
    values: Vec<SwiftExpression>,
    span: SpanId,
    caller: Option<CallerLocation>,
}

impl Defaulted<'_> {
    /// `method` of the witness, asked of `left` and `right` at `site`, where Rust's default
    /// calls it inside the library.
    fn compared(
        &self,
        method: &str,
        site: LibrarySite,
        left: &SwiftExpression,
        right: &SwiftExpression,
    ) -> SwiftExpression {
        self.comparing
            .clone()
            .member(method)
            .call_with(vec![
                Argument::unlabelled(left.clone()),
                Argument::unlabelled(right.clone()),
                Argument {
                    label: Some("at".to_owned()),
                    value: std_location(StdPanicSite::Library(site)),
                },
            ])
            .tried()
    }
}

fn boolean() -> SwiftType {
    SwiftType::named("Swift", &["Bool"])
}

impl<'ir> Lowering<'ir, '_> {
    /// `choice` of `arguments`, the receiver first, by the impl of `Ord` `call` selects.
    pub(super) fn chosen_call(
        &mut self,
        choice: Choice,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(proof) = proof_of(&call.proofs, StdTrait::Ord) else {
            self.module.error(
                span,
                "rydshift: a call of an operator's method without its impl",
            );
            return None;
        };
        let Some(element) = arguments.first().map(|argument| &argument.ty) else {
            self.module.error(span, OTHER_VALUES);
            return None;
        };
        let witness = SwiftExpression::TypeName(self.module.witness_type(proof, span)?);
        let values = self.operands(arguments.iter(), out)?;
        let overrides = self.ord_overrides(proof, choice.method());
        // Rust's untracked default owns its panic location. Calling the witness lets the
        // runtime default ignore the handed caller while an integer's override consumes it.
        if matches!(choice, Choice::Clamp) && overrides == Some(false) {
            let mut handed = values;
            let method = if self.module.has_glue(element, span)? {
                handed.push(SwiftExpression::Metatype(
                    self.module.drop_glue_type(element, span)?,
                ));
                choice.dropping()
            } else {
                choice.method()
            };
            return Some(witness.member(method).call(handed).tried());
        }
        match overrides {
            Some(true) => return Some(witness.member(choice.method()).call(values).tried()),
            Some(false) => {}
            // An impl generic code is handed chooses, handed what drops what it does not give back
            // where its own method does not drop it itself.
            None => {
                if !self.module.has_glue(element, span)? {
                    return Some(witness.member(choice.method()).call(values).tried());
                }
                let mut handed = values;
                handed.push(SwiftExpression::Metatype(
                    self.module.drop_glue_type(element, span)?,
                ));
                return Some(witness.member(choice.dropping()).call(handed).tried());
            }
        }
        let mut held = Vec::new();
        for value in values {
            held.push(if self.settled(&value) {
                value
            } else {
                self.spill(value, out)
            });
        }
        let defaulted = Defaulted {
            ty: element,
            comparing: witness.member("Comparing"),
            values: held,
            span,
            caller: handed_location(call),
        };
        match choice {
            Choice::Max => {
                self.defaulted_choice(choice, LibrarySite::OrdMaxCompare, &defaulted, out)
            }
            Choice::Min => {
                self.defaulted_choice(choice, LibrarySite::OrdMinCompare, &defaulted, out)
            }
            Choice::Clamp => self.defaulted_clamp(&defaulted, out),
        }
    }

    /// Whether the impl `proof` selects writes its own `method`: `None` where the impl is one
    /// generic code is handed, which may or may not.
    fn ord_overrides(&self, proof: &Proof, method: &str) -> Option<bool> {
        if method == "clamp" && matches!(&proof.trait_ref.self_ty, Type::Int(_)) {
            return Some(true);
        }
        match &proof.source {
            ProofSource::Local(symbol) => {
                let context = self.module.context;
                let implementation = context.index.implementation(*symbol)?;
                Some(implementation.functions.iter().any(|function| {
                    context
                        .index
                        .item_name(context.krate, function.symbol)
                        .as_deref()
                        == Some(method)
                }))
            }
            // The standard library's impls of `Ord` for what has glue keep the defaults.
            ProofSource::Standard | ProofSource::Builtin => Some(false),
            ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. }
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_)
            | ProofSource::TypeIdentity(_)
            | ProofSource::Platform
            | ProofSource::OpaqueZip
            | ProofSource::HandedTypeIdentity(_) => None,
        }
    }

    /// The drops of `held`, each of `ty`, in order, the rest as one panics.
    fn dropped_each(
        &self,
        ty: &Type,
        held: &[&SwiftExpression],
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        let mut drops = Vec::new();
        for value in held {
            drops.push(self.module.drop_value(ty, (*value).clone(), span)?);
        }
        Some(drop_each(drops))
    }

    /// `body`, whose panic drops `held`, each of `ty`, in order, as it unwinds.
    fn compared_holding(
        &mut self,
        ty: &Type,
        held: &[&SwiftExpression],
        body: Vec<Statement>,
        span: SpanId,
    ) -> Option<Statement> {
        let dropped = self.dropped_each(ty, held, span)?;
        let panic = self.fresh("panic");
        Some(Statement::Do {
            label: None,
            body,
            catch: Some(Catch {
                name: panic.clone(),
                thrown: panic_type(),
                body: self.unwinding_catch(&panic, dropped),
            }),
        })
    }

    /// `Ord::max`'s default, `if other < self { self } else { other }`, or `min`'s, which keeps
    /// `other` there.
    fn defaulted_choice(
        &mut self,
        choice: Choice,
        site: LibrarySite,
        defaulted: &Defaulted<'_>,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let (ty, span) = (defaulted.ty, defaulted.span);
        let [value, other] = defaulted.values.as_slice() else {
            self.module.error(span, OTHER_VALUES);
            return None;
        };
        let less = self.fresh("less");
        out.push(declared(&less, boolean()));
        let compared = defaulted.compared("lt", site, other, value);
        let comparison =
            self.compared_holding(ty, &[other, value], vec![assigned(&less, compared)], span)?;
        out.push(comparison);
        let (given_when_less, given_otherwise) = match choice {
            Choice::Max | Choice::Clamp => (value, other),
            Choice::Min => (other, value),
        };
        let given = self.fresh("chosen");
        out.push(declared(&given, self.named_ty(ty, span)?));
        let mut then = self.module.drop_value(ty, given_otherwise.clone(), span)?;
        then.push(assigned(&given, given_when_less.clone()));
        let mut otherwise = self.module.drop_value(ty, given_when_less.clone(), span)?;
        otherwise.push(assigned(&given, given_otherwise.clone()));
        out.push(Statement::If {
            condition: SwiftExpression::name(&less),
            then,
            otherwise: Some(otherwise),
        });
        Some(SwiftExpression::name(&given))
    }

    /// `Ord::clamp`'s default: `min <= max` asserted, then `self < min` and `self > max`. What
    /// it does not give back is dropped, the last parameter first.
    fn defaulted_clamp(
        &mut self,
        defaulted: &Defaulted<'_>,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let (ty, span) = (defaulted.ty, defaulted.span);
        let [value, low, high] = defaulted.values.as_slice() else {
            self.module.error(span, OTHER_VALUES);
            return None;
        };
        let below = self.fresh("below");
        let above = self.fresh("above");
        let ordered = self.fresh("ordered");
        let Some(caller) = defaulted.caller else {
            self.module
                .error(span, "rydshift: `Ord::clamp` without its caller location");
            return None;
        };
        let location = self.caller_location(caller, span)?;
        out.push(declared(&below, boolean()));
        out.push(declared(&above, boolean()));
        let body = vec![
            Statement::Let {
                name: ordered.clone(),
                ty: Some(boolean()),
                value: Some(defaulted.compared("le", LibrarySite::OrdClampBounds, low, high)),
            },
            Statement::If {
                condition: SwiftExpression::Prefix {
                    operator: "!",
                    operand: Box::new(SwiftExpression::name(&ordered)),
                },
                then: vec![Statement::Expression(
                    Runtime::Panics
                        .value()
                        .member("raise")
                        .call_with(vec![
                            Argument::unlabelled(SwiftExpression::Literal(Literal::String(
                                "assertion failed: min <= max".to_owned(),
                            ))),
                            Argument {
                                label: Some("at".to_owned()),
                                value: location,
                            },
                        ])
                        .tried(),
                )],
                otherwise: None,
            },
            assigned(
                &below,
                defaulted.compared("lt", LibrarySite::OrdClampBelow, value, low),
            ),
            Statement::If {
                condition: SwiftExpression::name(&below),
                then: vec![assigned(
                    &above,
                    SwiftExpression::Literal(Literal::Bool(false)),
                )],
                otherwise: Some(vec![assigned(
                    &above,
                    defaulted.compared("gt", LibrarySite::OrdClampAbove, value, high),
                )]),
            },
        ];
        let comparisons = self.compared_holding(ty, &[high, low, value], body, span)?;
        out.push(comparisons);
        let given = self.fresh("clamped");
        out.push(declared(&given, self.named_ty(ty, span)?));
        let mut to_low = self.dropped_each(ty, &[high, value], span)?;
        to_low.push(assigned(&given, low.clone()));
        let mut to_high = self.dropped_each(ty, &[low, value], span)?;
        to_high.push(assigned(&given, high.clone()));
        let mut kept = self.dropped_each(ty, &[high, low], span)?;
        kept.push(assigned(&given, value.clone()));
        out.push(Statement::If {
            condition: SwiftExpression::name(&below),
            then: to_low,
            otherwise: Some(vec![Statement::If {
                condition: SwiftExpression::name(&above),
                then: to_high,
                otherwise: Some(kept),
            }]),
        });
        Some(SwiftExpression::name(&given))
    }
}
