//! The functions of `std::thread`: a `thread_local!`'s key, the runtime's `LocalKey`, whose
//! methods act on the one thread's value as Rust's do; the rest is not translated.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::thread::ThreadFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::locals::LocalKeyMember;
use super::super::untranslated::Untranslated;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn thread_call(
        &self,
        function: ThreadFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        // What the key holds: the type argument of the `LocalKey` the method is called on.
        let held = arguments.first().and_then(|key| {
            if let Type::Std(StdType::LocalKey, held) = key.ty.peel_references() {
                held.first()
            } else {
                None
            }
        });
        // `set`, `take` and `replace` are a key's of a `Cell` or of a `RefCell`, which its type
        // argument says.
        let holds = |cell: StdType| matches!(held, Some(Type::Std(kind, _)) if *kind == cell);
        let by_cell = |of_cell: LocalKeyMember, of_ref_cell: LocalKeyMember| {
            if holds(StdType::Cell) {
                Some(of_cell)
            } else if holds(StdType::RefCell) {
                Some(of_ref_cell)
            } else {
                None
            }
        };
        let member = match function {
            ThreadFunction::LocalKeyWith => Some(LocalKeyMember::With),
            ThreadFunction::LocalKeyTryWith => Some(LocalKeyMember::TryWith),
            ThreadFunction::LocalKeyGet => Some(LocalKeyMember::Get),
            ThreadFunction::LocalKeyUpdate => Some(LocalKeyMember::Update),
            ThreadFunction::LocalKeyWithBorrow => Some(LocalKeyMember::WithBorrow),
            ThreadFunction::LocalKeySet => {
                by_cell(LocalKeyMember::SetCell, LocalKeyMember::SetRefCell)
            }
            ThreadFunction::LocalKeyTake => {
                by_cell(LocalKeyMember::TakeCell, LocalKeyMember::TakeRefCell)
            }
            ThreadFunction::LocalKeyReplace => {
                by_cell(LocalKeyMember::ReplaceCell, LocalKeyMember::ReplaceRefCell)
            }
            // The closure is lent the guard where the value is written through a reference
            // object, and the value where it is an object.
            ThreadFunction::LocalKeyWithBorrowMut => held
                .and_then(|cell| {
                    if let Type::Std(StdType::RefCell, value) = cell {
                        value.first()
                    } else {
                        None
                    }
                })
                .map(|value| {
                    if self.reference_is_boxed(value) {
                        LocalKeyMember::WithBorrowMut
                    } else {
                        LocalKeyMember::WithBorrowMutObject
                    }
                }),
            ThreadFunction::Spawn
            | ThreadFunction::Sleep
            | ThreadFunction::SleepMs
            | ThreadFunction::Park
            | ThreadFunction::ParkTimeout
            | ThreadFunction::AvailableParallelism
            | ThreadFunction::Current
            | ThreadFunction::Scope
            | ThreadFunction::ScopeSpawn
            | ThreadFunction::ScopedJoinHandleJoin
            | ThreadFunction::ScopedJoinHandleIsFinished
            | ThreadFunction::ScopedJoinHandleThread
            | ThreadFunction::JoinHandleJoin
            | ThreadFunction::JoinHandleIsFinished
            | ThreadFunction::JoinHandleThread
            | ThreadFunction::BuilderNew
            | ThreadFunction::BuilderName
            | ThreadFunction::BuilderStackSize
            | ThreadFunction::BuilderSpawn
            | ThreadFunction::BuilderSpawnScoped
            | ThreadFunction::ThreadName
            | ThreadFunction::ThreadId
            | ThreadFunction::ThreadUnpark
            | ThreadFunction::ThreadIdAsU64 => {
                return self.reject_untranslated(Untranslated::Threads, span);
            }
        };
        let Some(member) = member else {
            return self.rejected(
                span,
                "rydshift: a method of a thread's own cell on a key of no `Cell` or `RefCell`",
            );
        };
        let mut operands: Vec<_> = values.collect();
        // `take` leaves the default behind, which the record of `Default` makes.
        if matches!(
            member,
            LocalKeyMember::TakeCell | LocalKeyMember::TakeRefCell
        ) {
            let Some(proof) = impls
                .iter()
                .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Default))
            else {
                return self.rejected(
                    span,
                    "rydshift: a `take` of a thread's own cell without the `Default` it makes",
                );
            };
            let Some(record) = self.trait_record(proof, span) else {
                return self.js.undefined();
            };
            operands.push(record);
        }
        if function == ThreadFunction::LocalKeySet {
            operands.extend(held.and_then(|cell| match cell {
                Type::Std(StdType::Cell | StdType::RefCell, value) => {
                    value.first().and_then(|value| self.drop_function(value))
                }
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Reference { .. }
                | Type::RawPointer { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Host(_)
                | Type::Adt(..)
                | Type::Std(_, _)
                | Type::Parameter(_)
                | Type::Projection { .. } => None,
            }));
        }
        self.js.call(
            self.runtime_member(RuntimeValue::LocalKey, member.as_str()),
            operands,
        )
    }
}
