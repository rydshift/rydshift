//! A struct or an enum of the crate's that keeps its destructor, made again of the other side's:
//! what it is made keeps one that runs the original's over a view of the value it drops, which
//! reads that value made back, keeping the original's destructor, and writes it made again,
//! keeping the one it keeps, as Rust runs it over the value itself.

use super::{Adts, Recast, Recaster, declared_function};
use crate::drops::KEPT_DESTRUCTOR;
use crate::runtime::Runtime;
use crate::runtime::thrown::{panic_type, panics};
use crate::swift::{Argument, Expression, Function, Param, Statement, Type as SwiftType};

impl Adts<'_, '_> {
    /// The functions of `recast`'s type, which keeps its destructor: `recaster`'s, which makes
    /// the destructor what it makes keeps, and the one beside it that makes a value keeping the
    /// destructor it is handed, which both call.
    pub(super) fn kept_functions(
        &self,
        recaster: &Recaster,
        recast: &Recast<'_>,
    ) -> Option<Vec<Function>> {
        let keeping = format!("{}_keeping", recaster.name);
        let destructor = |of: &[SwiftType]| SwiftType::Function {
            params: vec![Runtime::MutRef.ty(vec![recast.at(of)])],
            throws: Some(Box::new(panic_type())),
            output: Box::new(SwiftType::unit()),
        };
        // Each closure the function is handed, in its order, and the same toward the other way.
        let mut toward = Vec::new();
        let mut back = Vec::new();
        for position in 0..recast.names.len() {
            let part = Expression::name(&format!("part{position}"));
            let returning = Expression::name(&format!("back{position}"));
            toward.push(part.clone());
            toward.push(returning.clone());
            back.push(returning);
            back.push(part);
        }
        let made = |value: Expression, closures: &[Expression], kept: Expression| {
            let mut arguments = vec![value];
            arguments.extend(closures.iter().cloned());
            arguments.push(kept);
            Expression::name(&keeping).call(arguments)
        };
        let place = Expression::name("place").member("value");
        let read = made(place.clone(), &back, Expression::name("destructor"));
        let written = made(
            Expression::name("written"),
            &toward,
            place.clone().member(KEPT_DESTRUCTOR),
        );
        let view = Runtime::MutRef.value().call_with(vec![
            Argument {
                label: Some("get".to_owned()),
                value: Expression::Closure {
                    params: Vec::new(),
                    throws: None,
                    output: recast.at(&recast.from),
                    body: vec![Statement::Return(Some(read))],
                },
            },
            Argument {
                label: Some("set".to_owned()),
                value: Expression::Closure {
                    params: vec![("written".to_owned(), recast.at(&recast.from))],
                    throws: None,
                    output: SwiftType::unit(),
                    body: vec![Statement::Assign {
                        target: place,
                        value: written,
                    }],
                },
            },
        ]);
        let lent = Runtime::MutRef.ty(vec![recast.at(&recast.to)]);
        let body = vec![
            Statement::Let {
                name: "destructor".to_owned(),
                ty: None,
                value: Some(Expression::name("held").member(KEPT_DESTRUCTOR)),
            },
            // Swift's compiler crashes on a closure that throws `Panic` handed straight to a
            // property of a generic type: it is held in a constant of its type first.
            Statement::Let {
                name: "kept".to_owned(),
                ty: Some(destructor(&recast.to)),
                value: Some(Expression::Closure {
                    params: vec![("place".to_owned(), lent)],
                    throws: Some(panics()),
                    output: SwiftType::unit(),
                    body: vec![Statement::Expression(
                        Expression::name("destructor").call(vec![view]).tried(),
                    )],
                }),
            },
            Statement::Return(Some(made(
                Expression::name("held"),
                &toward,
                Expression::name("kept"),
            ))),
        ];
        let within = self.within(recast, true);
        let keeping_body = self.rebuilt(
            Expression::name("held"),
            recast,
            &within,
            Some(Expression::name(KEPT_DESTRUCTOR)),
        )?;
        let kept = Param {
            label: None,
            name: KEPT_DESTRUCTOR.to_owned(),
            ty: destructor(&recast.to),
            inout: false,
            escaping: true,
        };
        Some(vec![
            declared_function(&recaster.name, recast, true, None, body),
            declared_function(&keeping, recast, true, Some(kept), keeping_body),
        ])
    }
}
