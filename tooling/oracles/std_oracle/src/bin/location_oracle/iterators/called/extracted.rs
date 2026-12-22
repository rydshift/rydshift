//! Where the standard library calls a closure that tracks its caller after the call that takes it
//! returns: a searcher's predicate as it steps, each collection's `extract_if` as it is iterated,
//! and what a spawned thread runs.

use std::io;

use super::super::super::record_caught;
use super::fail;

pub(super) fn record_extracted_sites() -> io::Result<()> {
    // A searcher calls its closure through `MultiCharEq::matches`, as it steps.
    record_caught("strPatternPredicateCalled", || {
        let _piece = "a-b"
            .split(
                #[track_caller]
                |_: char| fail::<bool>(),
            )
            .next();
    })?;
    record_caught("vecExtractIfNextCalled", || {
        let mut values = vec![1_u8];
        let _taken = values
            .extract_if(
                ..,
                #[track_caller]
                |_: &mut u8| fail::<bool>(),
            )
            .next();
    })?;
    record_caught("linkedListExtractIfNextCalled", || {
        let mut list = std::collections::LinkedList::from([1_u8]);
        let _taken = list
            .extract_if(
                #[track_caller]
                |_: &mut u8| fail::<bool>(),
            )
            .next();
    })?;
    record_caught("hashMapExtractIfNextCalled", || {
        let mut map = std::collections::HashMap::from([(1_u8, 1_u8)]);
        let _taken = map
            .extract_if(
                #[track_caller]
                |_: &u8, _: &mut u8| fail::<bool>(),
            )
            .next();
    })?;
    record_caught("hashSetExtractIfNextCalled", || {
        let mut set = std::collections::HashSet::from([1_u8]);
        let _taken = set
            .extract_if(
                #[track_caller]
                |_: &u8| fail::<bool>(),
            )
            .next();
    })?;
    record_caught("btreeMapExtractIfNextCalled", || {
        let mut map = std::collections::BTreeMap::from([(1_u8, 1_u8)]);
        let _taken = map
            .extract_if(
                ..,
                #[track_caller]
                |_: &u8, _: &mut u8| fail::<bool>(),
            )
            .next();
    })?;
    record_caught("btreeSetExtractIfNextCalled", || {
        let mut set = std::collections::BTreeSet::from([1_u8]);
        let _taken = set
            .extract_if(
                ..,
                #[track_caller]
                |_: &u8| fail::<bool>(),
            )
            .next();
    })?;
    // A thread calls what it runs after the spawn returns; its panic, which the hook saw, is
    // carried on without calling the hook again.
    record_caught("threadSpawnCalled", || {
        if let Err(payload) = std::thread::spawn(
            #[track_caller]
            || fail::<()>(),
        )
        .join()
        {
            std::panic::resume_unwind(payload);
        }
    })?;
    Ok(())
}
