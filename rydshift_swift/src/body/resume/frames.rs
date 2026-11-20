//! The constructs a step resumes inside: a loop, which runs on once the step's iteration ends,
//! and a `do`, which catches what the step throws and goes on after it once its body ends.

use super::{Frame, Machine, Tail, called, local};
use crate::body::Lowering;
use crate::runtime::thrown::panic_type;
use crate::swift::{Catch, Expression, Statement};

impl Lowering<'_, '_> {
    /// A loop that holds a suspension: a function that runs its iterations until one ends other
    /// than at its end, each an iteration function of `body`.
    pub(super) fn looped(
        &mut self,
        label: Option<String>,
        body: Vec<Statement>,
        after: Tail,
        machine: &Machine,
        frames: &[Frame],
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let run = self.fresh("again");
        let iteration = self.fresh("iteration");
        let frame = Frame::Loop {
            label,
            run: run.clone(),
            after,
        };
        let inner: Vec<Frame> = frames.iter().cloned().chain([frame]).collect();
        let iterated = self.resumable(body, machine, &Tail::Again, &inner)?;
        out.push(local(&iteration, Vec::new(), machine, iterated));
        let ended = self.fresh("ended");
        let runs = vec![Statement::Loop {
            label: None,
            body: vec![
                Statement::Let {
                    name: ended.clone(),
                    ty: Some(machine.ended.clone()),
                    value: Some(called(&iteration)),
                },
                Statement::IfCase {
                    case: "again".to_owned(),
                    bindings: Vec::new(),
                    value: Expression::name(&ended),
                    then: vec![Statement::Continue(None)],
                },
                Statement::Return(Some(Expression::name(&ended))),
            ],
        }];
        out.push(local(&run, Vec::new(), machine, runs));
        out.push(Statement::Return(Some(called(&run))));
        Some(())
    }

    /// What runs `part`, a `do`'s body, as the `do` would: its catch where it throws, and what
    /// follows the `do` where it ends normally.
    pub(super) fn handled(
        &mut self,
        part: &str,
        frame: &Frame,
        machine: &Machine,
    ) -> Vec<Statement> {
        let Frame::Handler { caught, after, .. } = frame else {
            return vec![Statement::Return(Some(called(part)))];
        };
        let ended = self.fresh("ended");
        let mut statements = vec![Statement::Let {
            name: ended.clone(),
            ty: Some(machine.ended.clone()),
            value: None,
        }];
        let ran = Statement::Assign {
            target: Expression::name(&ended),
            value: called(part),
        };
        match caught {
            Some(caught) => {
                let thrown = self.fresh("thrown");
                statements.push(Statement::Do {
                    label: None,
                    body: vec![ran],
                    catch: Some(Catch {
                        name: thrown.clone(),
                        thrown: panic_type(),
                        body: vec![Statement::Assign {
                            target: Expression::name(&ended),
                            value: Expression::name(caught)
                                .call(vec![Expression::name(&thrown)])
                                .tried(),
                        }],
                    }),
                });
            }
            None => statements.push(ran),
        }
        statements.push(Statement::IfCase {
            case: "fell".to_owned(),
            bindings: Vec::new(),
            value: Expression::name(&ended),
            then: vec![Statement::Return(Some(called(after)))],
        });
        statements.push(Statement::Return(Some(Expression::name(&ended))));
        statements
    }

    /// `body`, what a step runs as it resumes inside `frames`, inside each of them again: the
    /// loop it is in runs on once its iteration ends, and the `do` it is in catches what it
    /// throws and goes on after it once its body ends.
    pub(super) fn entered(
        &mut self,
        body: Vec<Statement>,
        frames: &[Frame],
        machine: &Machine,
    ) -> Vec<Statement> {
        let mut body = body;
        for frame in frames.iter().rev() {
            let part = self.fresh("inner");
            let mut entered = vec![local(&part, Vec::new(), machine, body)];
            match frame {
                Frame::Loop { run, .. } => {
                    let ended = self.fresh("ended");
                    entered.push(Statement::Let {
                        name: ended.clone(),
                        ty: Some(machine.ended.clone()),
                        value: Some(called(&part)),
                    });
                    entered.push(Statement::IfCase {
                        case: "again".to_owned(),
                        bindings: Vec::new(),
                        value: Expression::name(&ended),
                        then: vec![Statement::Return(Some(called(run)))],
                    });
                    entered.push(Statement::Return(Some(Expression::name(&ended))));
                }
                Frame::Handler { .. } => entered.extend(self.handled(&part, frame, machine)),
            }
            body = entered;
        }
        body
    }
}
