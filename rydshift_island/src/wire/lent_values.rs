//! Where a shared reference a call gives back refers among the values it was lent behind shared
//! references, for a program that reads their addresses (`IslandExport::lent_values`): the export
//! notes where in its arguments it read each such value, and after its answer writes, for each
//! reference the answer gives to one, where in the answer the value is and where in the arguments
//! the one it refers to was read. The program gives its own reference there, as it lent it.

use crate::__rydshift_extern_core::any::TypeId;
use crate::__rydshift_extern_core::{mem, ptr};
use crate::__rydshift_extern_std::cell::RefCell;
use crate::__rydshift_extern_std::{convert::TryFrom, thread_local, vec::Vec};

use super::cells::type_of;
use super::{Encode, Input, TooLong};

/// A value read behind a shared reference: where the export holds it, its type, and where in the
/// arguments it was read.
struct Lent {
    address: usize,
    kind: TypeId,
    read_at: u32,
}

/// What one call notes: where its arguments lie and how many bytes they are, what it lent, the
/// buffer its answer is being written to, and each reference the answer gave to what it lent, by
/// where in that buffer the value is and where the lent one was read.
struct Calling {
    start: usize,
    length: usize,
    lent: Vec<Lent>,
    answer: Option<usize>,
    given: Vec<(usize, u32)>,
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
pub(super) fn lent<Value>(read_at: Option<u32>, value: &Value) {
    let Some(read_at) = read_at else {
        return;
    };
    let lent = Lent {
        address: ptr::from_ref(value).addr(),
        kind: type_of::<Value>(),
        read_at,
    };
    CALLS.with_borrow_mut(|calls| {
        if let Some(call) = calls.last_mut() {
            call.lent.push(lent);
        }
    });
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
/// innermost call and `value` is one the call lent.
pub(super) fn given<Value: ?Sized>(value: &Value, output: &mut Vec<u8>) {
    let buffer = ptr::from_ref::<Vec<u8>>(output).addr();
    let address = ptr::from_ref(value).cast::<()>().addr();
    CALLS.with_borrow_mut(|calls| {
        let Some(call) = calls.last_mut().filter(|call| call.answer == Some(buffer)) else {
            return;
        };
        let kind = type_of::<Value>();
        if let Some(lent) = call
            .lent
            .iter()
            .find(|lent| lent.address == address && lent.kind == kind)
        {
            call.given.push((output.len(), lent.read_at));
        }
    });
}

/// Writes after the answer, which starts `answer` bytes into `output`, each reference it gave to a
/// value the call lent: where in `output` its value is and where the one it refers to was read,
/// each a `u32`, then how many there are.
pub fn write_given(output: &mut Vec<u8>, answer: usize) -> Result<(), TooLong> {
    let given = CALLS.with_borrow_mut(|calls| {
        calls
            .last_mut()
            .map(|call| mem::take(&mut call.given))
            .unwrap_or_default()
    });
    for (at, read_at) in &given {
        let at = at.checked_add(answer).ok_or(TooLong(*at))?;
        u32::try_from(at).map_err(|_| TooLong(at))?.encode(output)?;
        read_at.encode(output)?;
    }
    u32::try_from(given.len())
        .map_err(|_| TooLong(given.len()))?
        .encode(output)
}
