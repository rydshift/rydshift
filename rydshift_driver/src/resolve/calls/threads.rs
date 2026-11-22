//! Trait implementations selected by calls on threads, each thread's own values and panics.

use rustc_middle::ty::GenericArgsRef;
use rustc_span::Span;
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::thread::ThreadFunction;
use rydshift_ir::std_item::unwind::UnwindFunction;

use super::super::body::BodyResolver;
use super::super::layouts::DemandKind;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// What a function of threads needs of the values it is called at: `take` of a thread's own
    /// cell leaves the default of what the cell holds, the impl's first type argument, behind.
    pub(super) fn thread_impls(
        &self,
        function: ThreadFunction,
        generic_args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        match function {
            ThreadFunction::LocalKeyTake => generic_args
                .types()
                .next()
                .map(|held| self.prove(StdTrait::Default, held, &[], span))
                .into_iter()
                .collect(),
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
            | ThreadFunction::ThreadIdAsU64
            | ThreadFunction::LocalKeyWith
            | ThreadFunction::LocalKeyTryWith
            | ThreadFunction::LocalKeySet
            | ThreadFunction::LocalKeyReplace
            | ThreadFunction::LocalKeyGet
            | ThreadFunction::LocalKeyUpdate
            | ThreadFunction::LocalKeyWithBorrow
            | ThreadFunction::LocalKeyWithBorrowMut => Vec::new(),
        }
    }

    /// What a function of panics needs of the values it is called at: `panic_any` boxes its
    /// payload as a `dyn Any`, which is told apart by the identity of its type and keeps the
    /// layout of the payload, which `size_of_val` of it reads.
    pub(super) fn unwind_impls(
        &self,
        function: UnwindFunction,
        generic_args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        match function {
            UnwindFunction::PanicAny => generic_args
                .types()
                .next()
                .map(|payload| {
                    let mut proof = self.prove(StdTrait::Any, payload, &[], span);
                    proof.layouts = Some(self.resolver.layout_site(
                        self.owner,
                        span,
                        DemandKind::Standard(vec![payload]),
                    ));
                    proof
                })
                .into_iter()
                .collect(),
            UnwindFunction::CatchUnwind
            | UnwindFunction::ResumeUnwind
            | UnwindFunction::SetHook
            | UnwindFunction::TakeHook
            | UnwindFunction::HookInfoPayload
            | UnwindFunction::HookInfoPayloadAsStr
            | UnwindFunction::HookInfoLocation
            | UnwindFunction::LocationCaller
            | UnwindFunction::LocationFile
            | UnwindFunction::LocationLine
            | UnwindFunction::LocationColumn => Vec::new(),
        }
    }
}
