//! Where a shared reference to a sized value a call gives back refers, for a program that reads
//! addresses (`IslandExport::lent_values`): to a value the call was lent, to a part of one or to
//! an element of a run of them, or to the island's own memory. The export notes where in its
//! arguments it read each value it was lent, and after its answer writes, for each reference the
//! answer gives, where in the answer the value is and where it refers. The program gives its own
//! reference to what it lent, or one to the part of it the path leads to, and any other lies where
//! the island has it.

use crate::__rydshift_extern_core::any::TypeId;
use crate::__rydshift_extern_core::{mem, ptr, slice};
use crate::__rydshift_extern_std::cell::RefCell;
use crate::__rydshift_extern_std::{convert::TryFrom, thread_local, vec::Vec};

use super::cells::{Walker, type_of};
use super::forget::Forget;
use super::located::{Found, Target};
use super::{Encode, Input, TooLong};

/// A value, or a run of them, read behind a reference: where the export holds it, its type or its
/// elements', how many there are of a run, and where in the arguments it was read.
struct Lent {
    at: *const (),
    kind: TypeId,
    count: Option<usize>,
    read_at: u32,
    /// Where the target is in what is held at `at`, `count` elements of a run.
    find: unsafe fn(*const (), usize, Target) -> Option<Vec<u32>>,
}

impl Lent {
    /// The path of parts to `target`, none where it is what was lent itself.
    fn path(&self, target: Target) -> Option<Vec<u32>> {
        if self.count.is_none() && target.is(self.at.addr(), self.kind) {
            return Some(Vec::new());
        }
        // SAFETY: what is lent is held until the call is over, and its answer is written before.
        unsafe { (self.find)(self.at, self.count.unwrap_or(1), target) }
    }
}

/// Where a reference the answer gives refers.
enum Refers {
    /// To what was read at a place in the arguments, or the part of it the path leads to.
    Lent { read_at: u32, path: Vec<u32> },
    /// To the island's own memory, at an address.
    Island(usize),
    /// To the value of an allocation both sides share, by its link, or the part of it the path
    /// leads to.
    Shared { link: u64, path: Vec<u32> },
}

/// What one call notes: where its arguments lie and how many bytes they are, what it lent, the
/// buffer its answer is being written to, and each reference the answer gave, by where in that
/// buffer the value is and where it refers.
struct Calling {
    start: usize,
    length: usize,
    lent: Vec<Lent>,
    answer: Option<usize>,
    given: Vec<(usize, Refers)>,
}

thread_local! {
    /// The calls on the thread that note what they lend, innermost last.
    static CALLS: RefCell<Vec<Calling>> = const { RefCell::new(Vec::new()) };
}

/// The frame of a call whose answer says where its references to what it was lent refer.
pub struct Frame(());

impl Frame {
    /// Notes where in `arguments`, the bytes of the call, each value lent behind a shared
    /// reference is read, until the frame ends.
    pub fn enter(arguments: &[u8]) -> Frame {
        CALLS.with_borrow_mut(|calls| {
            calls.push(Calling {
                start: arguments.as_ptr().addr(),
                length: arguments.len(),
                lent: Vec::new(),
                answer: None,
                given: Vec::new(),
            });
        });
        Frame(())
    }
}

impl Drop for Frame {
    fn drop(&mut self) {
        // Taken out first, so nothing is dropped while the calls are borrowed.
        drop(CALLS.with_borrow_mut(Vec::pop));
    }
}

/// Where in the arguments of the innermost call that notes them `input` reads next, where it reads
/// those.
pub(super) fn read_at(input: &Input<'_>) -> Option<u32> {
    let at = input.rest().as_ptr().addr();
    CALLS.with_borrow(|calls| {
        let call = calls.last()?;
        let offset = at
            .checked_sub(call.start)
            .filter(|offset| *offset <= call.length)?;
        // An offset no answer can name is of a value no reference given back can be found to.
        u32::try_from(offset).ok()
    })
}

/// Notes `value`, read where `read_at` says, as what the innermost call lent.
pub(super) fn lent<Value: Forget>(read_at: Option<u32>, value: &Value) {
    note(
        read_at,
        ptr::from_ref(value).cast(),
        type_of::<Value>(),
        None,
        find_in::<Value>,
    );
}

/// Notes `elements`, a run read where `read_at` says, as what the innermost call lent.
pub(super) fn lent_elements<Element: Forget>(read_at: Option<u32>, elements: &[Element]) {
    note(
        read_at,
        elements.as_ptr().cast(),
        type_of::<Element>(),
        Some(elements.len()),
        find_in_run::<Element>,
    );
}

fn note(
    read_at: Option<u32>,
    at: *const (),
    kind: TypeId,
    count: Option<usize>,
    find: unsafe fn(*const (), usize, Target) -> Option<Vec<u32>>,
) {
    let Some(read_at) = read_at else {
        return;
    };
    CALLS.with_borrow_mut(|calls| {
        if let Some(call) = calls.last_mut() {
            call.lent.push(Lent {
                at,
                kind,
                count,
                read_at,
                find,
            });
        }
    });
}

unsafe fn find_in<Value: Forget>(at: *const (), _count: usize, target: Target) -> Option<Vec<u32>> {
    // SAFETY: as the caller says, `at` is a `Value` held for the call.
    part_of(unsafe { &*at.cast::<Value>() }, target)
}

unsafe fn find_in_run<Element: Forget>(
    at: *const (),
    count: usize,
    target: Target,
) -> Option<Vec<u32>> {
    // SAFETY: as the caller says, `at` is the first of `count` elements held for the call.
    part_of_run(
        unsafe { slice::from_raw_parts(at.cast::<Element>(), count) },
        target,
    )
}

/// The path of parts to `target` in `elements`, whose first is which of them it is in.
pub(super) fn part_of_run<Element: Forget>(
    elements: &[Element],
    target: Target,
) -> Option<Vec<u32>> {
    let found = |index: usize| {
        let mut path = Vec::from([u32::try_from(index).ok()?]);
        path.extend(part_of(elements.get(index)?, target)?);
        Some(path)
    };
    // The element it lies in, where it lies in one, and otherwise what one of them owns.
    target
        .past(elements.as_ptr().addr())
        .and_then(|past| past.checked_div(size_of::<Element>()))
        .and_then(found)
        .or_else(|| (0..elements.len()).find_map(found))
}

/// The path of parts to `target` in `value`, none where it is the value itself.
pub(super) fn part_of<Value: Forget>(value: &Value, target: Target) -> Option<Vec<u32>> {
    let mut walker = Walker::locating(target);
    walker.visit(value);
    walker.located().map(|Found { path, .. }| path)
}

/// Writes by `body` the answer of the innermost call to `output`, noting each reference written
/// to `output` itself that refers to a value the call lent.
pub fn answering<Answer>(
    output: &mut Vec<u8>,
    body: impl FnOnce(&mut Vec<u8>) -> Answer,
) -> Answer {
    /// Ends the answer as its write ends, however it ends.
    struct Answered;
    impl Drop for Answered {
        fn drop(&mut self) {
            set_answer(None);
        }
    }
    set_answer(Some(ptr::from_ref::<Vec<u8>>(output).addr()));
    let _answered = Answered;
    body(output)
}

/// Sets the buffer the innermost call's answer is being written to.
fn set_answer(answer: Option<usize>) {
    CALLS.with_borrow_mut(|calls| {
        if let Some(call) = calls.last_mut() {
            call.answer = answer;
        }
    });
}

/// Notes a reference to `value` about to be written to `output`, where that is the answer of the
/// innermost call. One to a slice, to text or to a trait object says where it lies itself.
pub(super) fn given<Value: ?Sized>(value: &Value, output: &mut Vec<u8>) {
    if size_of::<&Value>() != size_of::<usize>() {
        return;
    }
    let buffer = ptr::from_ref::<Vec<u8>>(output).addr();
    let address = ptr::from_ref(value).cast::<()>().addr();
    let target = Target::sized(address, type_of::<Value>());
    CALLS.with_borrow_mut(|calls| {
        let Some(call) = calls.last_mut().filter(|call| call.answer == Some(buffer)) else {
            return;
        };
        let lent = call.lent.iter().find_map(|lent| {
            Some(Refers::Lent {
                read_at: lent.read_at,
                path: lent.path(target)?,
            })
        });
        let refers = lent.unwrap_or_else(|| {
            super::shared::located(target).map_or(Refers::Island(address), |(link, path)| {
                Refers::Shared { link, path }
            })
        });
        call.given.push((output.len(), refers));
    });
}

fn count(count: usize) -> Result<u32, TooLong> {
    u32::try_from(count).map_err(|_| TooLong(count))
}

/// Writes how many parts are on `path`, then each, a `u32`.
fn write_path(path: &[u32], output: &mut Vec<u8>) -> Result<(), TooLong> {
    count(path.len())?.encode(output)?;
    path.iter().try_for_each(|step| step.encode(output))
}

/// Writes after the answer, which starts `answer` bytes into `output`, each reference it gave:
/// where in `output` its value is, a `u32`, and where it refers, a byte for which way and then
/// where what it was lent was read or the link of a shared allocation, with the path of parts from
/// there, or the island's address; then how many bytes all of that is.
pub fn write_given(output: &mut Vec<u8>, answer: usize) -> Result<(), TooLong> {
    let given = CALLS.with_borrow_mut(|calls| {
        calls
            .last_mut()
            .map(|call| mem::take(&mut call.given))
            .unwrap_or_default()
    });
    let start = output.len();
    for (at, refers) in &given {
        count(at.checked_add(answer).ok_or(TooLong(*at))?)?.encode(output)?;
        match refers {
            Refers::Lent { read_at, path } => {
                0_u8.encode(output)?;
                read_at.encode(output)?;
                write_path(path, output)?;
            }
            Refers::Island(address) => {
                1_u8.encode(output)?;
                u64::try_from(*address)
                    .map_err(|_| TooLong(*address))?
                    .encode(output)?;
            }
            Refers::Shared { link, path } => {
                2_u8.encode(output)?;
                link.encode(output)?;
                write_path(path, output)?;
            }
        }
    }
    count(output.len().saturating_sub(start))?.encode(output)
}
