//! Runs of text lent where the program's allocation of them is, whose elements borrow text their
//! holder read: two lends at once from two threads, and one past its call, share each element and
//! what it borrows, which outlives the holder that read it while another lend holds it.

use std::string::String;
use std::sync::Barrier;
use std::thread;
use std::vec::Vec;

use super::allocations::unplaced_text;
use super::lend::lent;
use crate::wire::Malformed;
use crate::wire::lend::Held;

/// `elements`, each as it crosses, as the program lends a run of them from the element `first` of
/// `allocation`.
pub(super) fn placed(allocation: u64, first: u64, elements: &[Vec<u8>]) -> Vec<u8> {
    let length = u32::try_from(elements.len()).unwrap_or(u32::MAX) | (1 << 31);
    let mut written = [
        &length.to_le_bytes()[..],
        &[1],
        &allocation.to_le_bytes(),
        &first.to_le_bytes(),
    ]
    .concat();
    for element in elements {
        written.extend_from_slice(element);
    }
    written
}

/// `texts` as the program lends a run of them from the element `first` of `allocation`, each text
/// in no allocation the island keeps a copy of, so the holder that reads it keeps it.
pub(super) fn placed_texts(allocation: u64, first: u64, texts: &[&str]) -> Vec<u8> {
    let texts: Vec<Vec<u8>> = texts.iter().map(|text| unplaced_text(text)).collect();
    placed(allocation, first, &texts)
}

/// Where `run` lies, then where each of its texts does.
pub(super) fn addresses(run: &[&str]) -> Vec<usize> {
    let texts = run.iter().map(|text| text.as_ptr().addr());
    std::iter::once(run.as_ptr().addr()).chain(texts).collect()
}

/// Where a run lies and what it holds, with where each of its texts lies.
type Seen = Result<(Vec<usize>, String), Malformed>;

fn seen(run: Result<&[&str], Malformed>) -> Seen {
    run.map(|run| (addresses(run), run.join(" ")))
}

#[test]
fn two_threads_lending_one_run_at_once_share_its_elements() {
    let bytes = placed_texts(0x7101, 0, &["one", "two"]);
    let (first_lent, both_lent, first_over) = (Barrier::new(2), Barrier::new(2), Barrier::new(2));
    let (first, second): (Seen, Seen) = thread::scope(|scope| {
        let first = scope.spawn(|| {
            let held = Held::new();
            let lent_here = seen(lent(&bytes, &held));
            first_lent.wait();
            both_lent.wait();
            drop(held);
            first_over.wait();
            lent_here
        });
        let second = scope.spawn(|| {
            first_lent.wait();
            let held = Held::new();
            let run = lent(&bytes, &held);
            let lent_here = seen(run.clone());
            both_lent.wait();
            first_over.wait();
            // What the first holder read is the slots' now, which this lend still borrows.
            let after = seen(run);
            (lent_here, after)
        });
        let first = first.join().unwrap_or(Err(Malformed::Truncated));
        let (second, after) = second
            .join()
            .unwrap_or((Err(Malformed::Truncated), Err(Malformed::Truncated)));
        assert_eq!(second, after, "the first holder's end moves nothing");
        (first, second)
    });
    let first = first.expect("the first thread's run is read");
    assert_eq!(first.1, "one two");
    assert_eq!(second, Ok(first), "both threads read one run, where it is");
    let held = Held::new();
    let again = seen(lent(&bytes, &held));
    assert_eq!(again.map(|again| again.1), Ok("one two".into()));
}

#[test]
fn a_run_borrowed_past_its_call_is_shared_with_a_later_lend() -> Result<(), Malformed> {
    let bytes = placed_texts(0x7201, 0, &["kept", "", "too"]);
    let (longer, call) = (Held::answered(), Held::new());
    let kept = seen(lent(&bytes, &longer))?;
    let run: &[&str] = lent(&bytes, &call)?;
    assert_eq!(seen(Ok(run))?, kept);
    // The borrow past its call ends first, and what it read stays while the call borrows it.
    drop(longer);
    assert_eq!((addresses(run), run.join(" ")), kept);
    Ok(())
}

#[test]
fn a_lend_past_its_call_shares_what_a_call_lent_first() -> Result<(), Malformed> {
    let bytes = placed_texts(0x7301, 1, &["first", "second"]);
    let (call, longer) = (Held::new(), Held::answered());
    let during = seen(lent(&bytes, &call))?;
    let kept: &[&str] = lent(&bytes, &longer)?;
    assert_eq!(seen(Ok(kept))?, during);
    drop(call);
    assert_eq!((addresses(kept), kept.join(" ")), during);
    drop(longer);
    // Once nothing borrows it, a run lent again is read anew where it lies.
    let after = Held::new();
    let again: &[&str] = lent(&placed_texts(0x7301, 1, &["third"]), &after)?;
    assert_eq!(again, ["third"]);
    Ok(())
}
