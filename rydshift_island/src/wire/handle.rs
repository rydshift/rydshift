//! A value that stays in the island: the host holds it by the address of the box it was moved
//! into, and hands that address back to lend the value, to give it back, or to drop it. An
//! address is the island's own `usize`, written as its bytes. A slice of values the island
//! keeps stays where it is, and the host is lent where its elements start and how many there
//! are. A value whose size only a pointer to it knows is held by its address and that pointer's
//! metadata.
//!
//! The box is one an `Arc` or an `Rc` of the value is made of where it is (`shared`): each is laid
//! out as two counts, one while the host holds the value, and then the value.

use crate::__rydshift_extern_core::alloc::Layout;
use crate::__rydshift_extern_core::mem::ManuallyDrop;
use crate::__rydshift_extern_core::ptr::Pointee;
use crate::__rydshift_extern_std::{alloc, boxed::Box, sync::Arc, vec::Vec};
use crate::__rydshift_extern_std::{ptr, slice};

use super::homes::{self, Home};
use super::{Decode, Encode, Handing, Input, Malformed, TooLong, cells, kept};

mod extent;
mod instances;

pub use self::extent::Extent;
pub use self::instances::{
    copy_instanced, give_boxed_instanced, give_instanced, release_instanced,
};

/// Where a value the host holds is in the island's memory.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Address(pub usize);

impl Encode for Address {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        output.extend_from_slice(&self.0.to_le_bytes());
        Ok(())
    }
}

impl Decode for Address {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        input.array().map(usize::from_le_bytes).map(Address)
    }
}

/// Moves `value` into a box of its own, for the host to hold by the box's address. What the
/// value may borrow of its call's arguments is kept as long.
pub fn give<Value>(value: Value) -> Address {
    let address = Arc::into_raw(Arc::new(value)).expose_provenance();
    kept::handed(address);
    Address(address)
}

/// Where a value the host holds is: its address, and what a pointer to it says beside that.
pub struct Placed<Value: ?Sized> {
    pub address: Address,
    pub extent: <Value as Pointee>::Metadata,
}

impl<Value: ?Sized> Clone for Placed<Value> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<Value: ?Sized> Copy for Placed<Value> {}

impl<Value> Placed<Value> {
    /// Where the sized value at `address` is.
    pub fn at(address: Address) -> Self {
        Placed {
            address,
            extent: (),
        }
    }
}

impl<Value: ?Sized> Placed<Value>
where
    <Value as Pointee>::Metadata: Extent,
{
    /// Where the value at `address` is, with the metadata `extent` is the word of.
    ///
    /// # Safety
    ///
    /// `extent` was given by [`Extent::word`] for a pointer to a `Value`.
    pub unsafe fn of_words(address: usize, extent: usize) -> Self {
        Placed {
            address: Address(address),
            // SAFETY: the caller's promise is `of_word`'s.
            extent: unsafe { Extent::of_word(extent) },
        }
    }

    /// The box the host holds the value by.
    pub fn home(self) -> *mut Value {
        ptr::from_raw_parts_mut(
            ptr::with_exposed_provenance_mut::<()>(self.address.0),
            self.extent,
        )
    }

    /// Where the value is now.
    fn pointer(self) -> *mut Value {
        ptr::from_raw_parts_mut(
            ptr::with_exposed_provenance_mut::<()>(homes::now(self.address.0)),
            self.extent,
        )
    }
}

impl<Value: ?Sized> Encode for Placed<Value>
where
    <Value as Pointee>::Metadata: Extent,
{
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.address.encode(output)?;
        if <<Value as Pointee>::Metadata as Extent>::CARRIED {
            output.extend_from_slice(&self.extent.word().to_le_bytes());
        }
        Ok(())
    }
}

impl<Value: ?Sized> Decode for Placed<Value>
where
    <Value as Pointee>::Metadata: Extent,
{
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let address = Address::decode(input)?;
        let extent = if <<Value as Pointee>::Metadata as Extent>::CARRIED {
            input.array().map(usize::from_le_bytes)?
        } else {
            0
        };
        // SAFETY: the host hands back what the island wrote for a `Value`: an address and the
        // word of its pointer's metadata, where it has any.
        Ok(unsafe { Placed::of_words(address.0, extent) })
    }
}

/// Where a value the island keeps is, which the host is lent for as long as whatever the value
/// is borrowed from.
pub fn show<Value: ?Sized>(value: &Value) -> Placed<Value> {
    let pointer = ptr::from_ref(value);
    let address = homes::home_of::<Value>(pointer.cast::<()>().expose_provenance());
    kept::shown(address);
    Placed {
        address: Address(address),
        extent: ptr::metadata(pointer),
    }
}

/// Where the value in `value` is, in a box the host holds from here on, as it holds what
/// [`give`] boxes. What the value may borrow of its call's arguments is kept as long.
pub fn give_boxed<Value: ?Sized>(value: Box<Value>) -> Placed<Value> {
    let pointer: *const Value = Arc::into_raw(Arc::<Value>::from(value));
    let address = pointer.cast::<()>().expose_provenance();
    kept::handed(address);
    Placed {
        address: Address(address),
        extent: ptr::metadata(pointer),
    }
}

/// The value at `address`, which the host gives back to the island.
///
/// # Safety
///
/// `address` was given by [`give`] for a `Value`, and is not handed back again.
pub unsafe fn take<Value>(address: Address) -> Value {
    // The call goes on with the value, which may still borrow what it kept.
    kept::handed_back(address.0).adopt();
    homes::come_home(address.0);
    let at = ptr::with_exposed_provenance::<ManuallyDrop<Value>>(address.0);
    // SAFETY: the box at `address` was made for a `Value` by `give`, and the caller hands it
    // over: nothing else holds it, and its value is moved out before it is freed.
    unsafe {
        let value = ptr::read(at.cast::<Value>());
        drop(Arc::from_raw(at));
        value
    }
}

/// Whether a value the host holds may change through a shared reference.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Inside {
    Frozen,
    Changing,
}

/// The value at `address`, inside what `input` reads: moved out of where it is kept where the host
/// gives it up, and otherwise its bits, which stand for it as long as what holds them is the
/// island's.
///
/// # Safety
///
/// As for [`take`] where the host gives the value up, and otherwise as for [`copied`].
pub unsafe fn read<Value>(address: Address, input: &Input<'_>, inside: Inside) -> Value {
    // SAFETY: each is what the caller promises of how `input` hands the value over.
    unsafe {
        match (input.handing(), inside) {
            (Handing::Taken, _) => take(address),
            (
                Handing::Lent | Handing::Answered | Handing::Borrowed | Handing::Shared,
                Inside::Changing,
            )
            | (Handing::Answered, Inside::Frozen) => cells::kept::read_kept(address),
            (Handing::Lent, Inside::Frozen) => copied(address),
            (Handing::Borrowed | Handing::Shared, Inside::Frozen) => {
                homes::leave(Home::of(Placed::<Value>::at(address)));
                copied(address)
            }
        }
    }
}

/// Where the value is whose address `input` has next, which the host first shares as the value of
/// an `Arc` or an `Rc`: one strong reference is made of it there.
pub fn shared<Value>(input: &Input<'_>) -> Option<*const Value> {
    let address = Address::decode(&mut Input::new(input.rest())).ok()?;
    homes::come_home(address.0);
    Some(ptr::with_exposed_provenance(address.0))
}

/// The box `placed` is, which the host gives back to the island: a value whose size only a
/// pointer to it knows is moved in no other way.
///
/// # Safety
///
/// `placed` was given by [`give`] or [`give_boxed`] for a `Value`, and is not handed back again.
pub unsafe fn take_boxed<Value: ?Sized>(placed: Placed<Value>) -> Box<Value>
where
    <Value as Pointee>::Metadata: Extent,
{
    kept::handed_back(placed.address.0).adopt();
    homes::come_home(placed.address.0);
    // SAFETY: the box at `placed` was made for a `Value`, and the caller hands it over: nothing
    // else holds it, and its value is moved out before it is freed.
    unsafe {
        let moved = boxed_bits(placed);
        drop(Arc::from_raw(placed.home() as *const ManuallyDrop<Value>));
        moved
    }
}

/// A box of its own of the bits of the value at `placed`.
///
/// # Safety
///
/// `placed` is a live value's, and only one of it and the box given is dropped.
unsafe fn boxed_bits<Value: ?Sized>(placed: Placed<Value>) -> Box<Value>
where
    <Value as Pointee>::Metadata: Extent,
{
    let from = placed.pointer();
    // SAFETY: the value is live, as the caller promises.
    let layout = Layout::for_value(unsafe { &*from });
    let into = if layout.size() == 0 {
        ptr::without_provenance_mut(layout.align())
    } else {
        // SAFETY: the layout is of a size that is not zero.
        unsafe { alloc::alloc(layout) }
    };
    if into.is_null() {
        alloc::handle_alloc_error(layout);
    }
    // SAFETY: `into` has room for the value, and is what a box of it is made of.
    unsafe {
        ptr::copy_nonoverlapping(from.cast::<u8>(), into, layout.size());
        Box::from_raw(ptr::from_raw_parts_mut(into.cast::<()>(), placed.extent))
    }
}

/// The box of the value at `placed`, inside what `input` reads, as [`read`] reads a value.
///
/// # Safety
///
/// As for [`take_boxed`] where the host gives the value up, and otherwise the box is never dropped
/// while the host holds the value.
pub unsafe fn read_boxed<Value: ?Sized>(placed: Placed<Value>, input: &Input<'_>) -> Box<Value>
where
    <Value as Pointee>::Metadata: Extent,
{
    // SAFETY: each is what the caller promises of how `input` hands the value over.
    unsafe {
        match input.handing() {
            Handing::Taken => take_boxed(placed),
            // Nothing lets go of the box but by forgetting it.
            Handing::Lent | Handing::Answered => Box::from_raw(placed.pointer()),
            Handing::Borrowed | Handing::Shared => {
                homes::leave(Home::of(placed));
                boxed_bits(placed)
            }
        }
    }
}

/// Where the value the host holds at the address `input` has next is now, which a reference read
/// there borrows: the host goes on holding it.
pub fn referred<Value>(address: Address) -> *mut Value {
    kept::lent(address.0);
    Placed::<Value>::at(address).pointer()
}

/// The value at `address`, lent.
///
/// # Safety
///
/// `address` is a `Value`'s, given by [`give`] or [`show`], and the value is neither dropped
/// nor changed while the borrow lasts.
pub unsafe fn borrow<'value, Value>(address: Address) -> &'value Value {
    // SAFETY: the caller's promise is `borrow_placed`'s.
    unsafe { borrow_placed(Placed::at(address)) }
}

/// The value at `placed`, lent.
///
/// # Safety
///
/// `placed` is a `Value`'s, given by [`give`], [`give_boxed`] or [`show`], and the value is
/// neither dropped nor changed while the borrow lasts.
pub unsafe fn borrow_placed<'value, Value: ?Sized>(placed: Placed<Value>) -> &'value Value
where
    <Value as Pointee>::Metadata: Extent,
{
    kept::lent(placed.address.0);
    // SAFETY: `placed` is a live `Value` that nothing changes while it is lent, as the caller
    // promises.
    unsafe { &*placed.pointer() }
}

/// A copy of the value at `address`, lent inside a value read for a call: it is let go of
/// without its destructor once the call is over, as the value stays where it is kept.
///
/// # Safety
///
/// As for [`borrow`], and the copy is never dropped, nor reached through after the call.
pub unsafe fn copied<Value>(address: Address) -> Value {
    // SAFETY: `borrow`'s promise is the caller's, and the copy is never dropped, so the value
    // is let go of only where it is kept.
    unsafe { ptr::read(borrow::<Value>(address)) }
}

/// The value at `address`, lent to be changed.
///
/// # Safety
///
/// `address` is a `Value`'s, given by [`give`] or [`show`], and nothing else reaches the value
/// while the borrow lasts.
pub unsafe fn borrow_mut<'value, Value>(address: Address) -> &'value mut Value {
    // SAFETY: the caller's promise is `borrow_placed_mut`'s.
    unsafe { borrow_placed_mut(Placed::at(address)) }
}

/// The value at `placed`, lent to be changed.
///
/// # Safety
///
/// `placed` is a `Value`'s, given by [`give`], [`give_boxed`] or [`show`], and nothing else
/// reaches the value while the borrow lasts.
pub unsafe fn borrow_placed_mut<'value, Value: ?Sized>(placed: Placed<Value>) -> &'value mut Value
where
    <Value as Pointee>::Metadata: Extent,
{
    kept::lent(placed.address.0);
    // SAFETY: `placed` is a live `Value` that only this borrow reaches, as the caller promises.
    unsafe { &mut *placed.pointer() }
}

/// The value at `placed`, lent as `borrow_placed` lends it, which may store what the call keeps
/// through the borrow: it keeps that from the end of the call.
///
/// # Safety
///
/// As for [`borrow_placed`].
pub unsafe fn borrow_storing<'value, Value: ?Sized>(placed: Placed<Value>) -> &'value Value
where
    <Value as Pointee>::Metadata: Extent,
{
    kept::storing(placed.address.0);
    // SAFETY: the caller's promise is `borrow_placed`'s.
    unsafe { borrow_placed(placed) }
}

/// The value at `placed`, lent as `borrow_placed_mut` lends it, which may store what the call
/// keeps: it keeps that from the end of the call.
///
/// # Safety
///
/// As for [`borrow_placed_mut`].
pub unsafe fn borrow_storing_mut<'value, Value: ?Sized>(placed: Placed<Value>) -> &'value mut Value
where
    <Value as Pointee>::Metadata: Extent,
{
    kept::storing(placed.address.0);
    // SAFETY: the caller's promise is `borrow_placed_mut`'s.
    unsafe { borrow_placed_mut(placed) }
}

/// Drops the value at `address`, which the host held and holds no more.
///
/// # Safety
///
/// As for [`take`].
pub unsafe fn release<Value>(address: Address) {
    // SAFETY: the caller's promise is `release_placed`'s.
    unsafe { release_placed(Placed::<Value>::at(address)) }
}

/// Drops the value at `placed`, which the host held and holds no more.
///
/// # Safety
///
/// `placed` was given by [`give`] or [`give_boxed`] for a `Value`, and is not handed back again.
pub unsafe fn release_placed<Value: ?Sized>(placed: Placed<Value>)
where
    <Value as Pointee>::Metadata: Extent,
{
    let keeps = kept::handed_back(placed.address.0);
    cells::referred::let_go(placed.pointer().cast::<()>().expose_provenance());
    homes::come_home(placed.address.0);
    // SAFETY: the box at `placed` was made for a `Value` by `give` or `give_boxed`, and the
    // caller hands it over: nothing else holds it.
    drop(unsafe { Arc::from_raw(placed.home()) });
    // What the value borrowed outlives it.
    drop(keeps);
}

/// Where the elements of a slice of values the island keeps start, and how many there are: the
/// island's own `usize`s, written as their bytes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Elements {
    pub start: Address,
    pub length: usize,
}

impl Encode for Elements {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.start.encode(output)?;
        output.extend_from_slice(&self.length.to_le_bytes());
        Ok(())
    }
}

impl Decode for Elements {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let start = Address::decode(input)?;
        let length = input.array().map(usize::from_le_bytes)?;
        Ok(Elements { start, length })
    }
}

/// Where the elements of `values` are, which the host is lent for as long as whatever the
/// slice is borrowed from.
pub fn show_elements<Value>(values: &[Value]) -> Elements {
    let start = values.as_ptr().expose_provenance();
    kept::shown(start);
    Elements {
        start: Address(start),
        length: values.len(),
    }
}

/// The slice at `elements`, lent.
///
/// # Safety
///
/// `elements` was given by [`show_elements`] for a slice of `Value`s that is neither dropped
/// nor changed while the borrow lasts.
pub unsafe fn borrow_elements<'value, Value>(elements: Elements) -> &'value [Value] {
    kept::lent(elements.start.0);
    // SAFETY: `elements` is a live slice of `Value`s that nothing changes while it is lent, as
    // the caller promises; its start is aligned and not null even where it holds none.
    unsafe {
        slice::from_raw_parts(
            ptr::with_exposed_provenance::<Value>(elements.start.0),
            elements.length,
        )
    }
}

/// The slice at `elements`, lent to be changed.
///
/// # Safety
///
/// `elements` was given by [`show_elements`] for a slice of `Value`s the host was lent
/// mutably, and nothing else reaches it while the borrow lasts.
pub unsafe fn borrow_elements_mut<'value, Value>(elements: Elements) -> &'value mut [Value] {
    kept::lent(elements.start.0);
    // SAFETY: `elements` is a live slice of `Value`s that only this borrow reaches, as the
    // caller promises; its start is aligned and not null even where it holds none.
    unsafe {
        slice::from_raw_parts_mut(
            ptr::with_exposed_provenance_mut::<Value>(elements.start.0),
            elements.length,
        )
    }
}
