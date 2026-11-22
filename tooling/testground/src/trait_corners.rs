//! Covers: fixtures::pin_box_mutation, fixtures::option_from_witness, fixtures::projection_no_type,
//! fixtures::box_as_mut, fixtures::trait_concrete_bounds, fixtures::associated_type_defaults,
//! fixtures::std_error_witnesses, fixtures::trait_combined_layouts,
//! fixtures::associated_name_collision, fixtures::owned_dyn_debug, fixtures::track_caller_boxed,
//! fixtures::trait_object_sized_associated, fixtures::from_owned_witnesses,
//! fixtures::trait_impl_sibling_layouts, fixtures::associated_generic_defaults,
//! fixtures::associated_default_bounds.
//! Corners of traits and witnesses: standard `From`, `AsMut` and `Error` impls handed to generic
//! code; a default associated type, and one generic over a parameter of its own that an impl of
//! more parameters takes, its layout read through generic code and an impl's method, and one
//! bounded through a where-clause of its own parameter, cloned and written; an impl
//! parameter named like an associated type; a concrete bound that needs no witness; a vtable
//! without a `Self: Sized` associated type; a projection of a type its trait never holds; layouts
//! of a GAT built from two parameters and of a sibling method; an owning `dyn Debug`; and a
//! `#[track_caller]` closure called through `dyn Fn`.

use std::collections::{BinaryHeap, VecDeque};
use std::error::Error;
use std::fmt::Debug;
use std::io;
use std::iter::Fuse;
use std::marker::PhantomData;
use std::panic::Location;
use std::pin::Pin;
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::mpsc::{RecvError, RecvTimeoutError, SendError, TryRecvError, TrySendError};

fn convert<Source, Target: From<Source>>(value: Source) -> Target {
    Target::from(value)
}

fn increment<T: AsMut<u32>>(mut value: T) -> T {
    *value.as_mut() += 1;
    value
}

fn source_is_none<Value: Error>(error: Option<Value>) -> bool {
    error.is_none_or(|error| error.source().is_none())
}

trait Concrete
where
    u8: Default,
{
    fn value() -> u8 {
        u8::default()
    }
}

impl Concrete for () {}

trait Make {
    type Item: Clone = String;
}

struct Made;

impl Make for Made {}

fn identity(value: <Made as Make>::Item) -> <Made as Make>::Item {
    value.clone()
}

trait HasItem {
    type Item;

    fn item(self) -> Self::Item;
}

struct Holder<Item>(Item);

impl<Item> HasItem for Holder<Item> {
    type Item = u8;

    fn item(self) -> u8 {
        7
    }
}

fn read_item<Value: HasItem>(value: Value) -> Value::Item {
    value.item()
}

trait Visible {
    type Hidden
    where
        Self: Sized;

    fn value(&self) -> u8;
}

impl Visible for Holder<u8> {
    type Hidden = String;

    fn value(&self) -> u8 {
        self.0
    }
}

pub struct Unbounded<Input> {
    pub inner: Fuse<Input>,
}

pub trait CombinedLayout {
    type Output<U>;

    fn combined_layout<U>(&self) -> usize;
}

impl<T> CombinedLayout for Holder<T> {
    type Output<U> = (T, U);

    fn combined_layout<U>(&self) -> usize {
        std::mem::size_of::<Self::Output<U>>()
    }
}

trait Values<T> {
    fn sorted(values: Vec<T>) -> Vec<T>;
    fn label() -> &'static str;
}

struct Sorter<T>(PhantomData<T>);

impl<T: Ord> Values<T> for Sorter<T> {
    fn sorted(mut values: Vec<T>) -> Vec<T> {
        values.sort();
        values
    }

    fn label() -> &'static str {
        "sorted"
    }
}

trait Pairing<Tag> {
    type Pair<Other> = (Tag, Other);

    fn pair_layout<Value>(&self) -> usize;
}

struct Triple<Left, Middle, Other>(Left, Middle, Other);

impl<Left, Middle, Other> Pairing<Left> for Triple<Left, Middle, Other> {
    fn pair_layout<Value>(&self) -> usize {
        std::mem::size_of::<Self::Pair<Value>>()
    }
}

trait Labelled<Tag: Clone + Debug> {
    type Pair<Value>: Clone + Debug
        = (Tag, Value)
    where
        Value: Clone + Debug;

    fn tag(&self) -> Tag;
}

struct Tagged<Name, Count>(Name, Count);

impl<Name: Clone + Debug, Count> Labelled<Name> for Tagged<Name, Count> {
    fn tag(&self) -> Name {
        self.0.clone()
    }
}

fn labelled_pair(
    tagged: &Tagged<String, u8>,
    value: char,
) -> <Tagged<String, u8> as Labelled<String>>::Pair<char> {
    (tagged.tag(), value)
}

fn labelled_size<Paired: Labelled<Tag>, Tag: Clone + Debug>() -> usize {
    std::mem::size_of::<Paired::Pair<u32>>()
}

fn pair_size<Paired: Pairing<Tag>, Tag>() -> usize {
    std::mem::size_of::<Paired::Pair<u64>>()
}

fn layout_through<Paired: Pairing<Tag>, Tag>(paired: &Paired) -> usize {
    paired.pair_layout::<u16>()
}

fn label<T: Ord>() -> &'static str {
    Sorter::<T>::label()
}

struct Wrapped<Value: ?Sized>(Value);

fn boxed_of<F: Fn(u8) + 'static>(function: F) -> Box<dyn Fn(u8)> {
    let boxed: Box<dyn Fn(u8)> = Box::new(function);
    boxed(1);
    boxed
}

fn called_through<F: Fn(u8)>(function: &F) {
    let object: &dyn Fn(u8) = function;
    object(2);
}

fn witnesses() {
    let mut pinned: Pin<Box<u32>> = Box::pin(4);
    *pinned.as_mut() += 3;
    let mut boxed = Box::new(4_u32);
    *boxed.as_mut() += 2;
    println!("{} {} {}", *pinned, *boxed, *increment(Box::new(8_u32)));
    let number: Option<u8> = convert(3_u8);
    let nested = convert::<Option<u8>, Option<Option<u8>>>(None);
    let text: Option<String> = convert(String::from("held"));
    println!("{number:?} {nested:?} {text:?}");
    let original = String::from("copy");
    let copied: String = convert(&original);
    let deque = VecDeque::from([1_u32, 2, 3]);
    let from_deque: Vec<u32> = convert(deque);
    let mut from_heap: Vec<u32> = convert(BinaryHeap::from([4_u32, 9, 1]));
    from_heap.sort();
    let error: io::Error = convert(io::ErrorKind::NotFound);
    let code: ExitCode = convert(0_u8);
    println!(
        "{copied} {original} {from_deque:?} {from_heap:?} {:?} {error} {}",
        error.kind(),
        code == ExitCode::SUCCESS
    );
    println!(
        "{} {} {} {} {} {}",
        source_is_none(None::<std::thread::AccessError>),
        source_is_none(None::<SendError<u8>>),
        source_is_none(None::<TrySendError<u8>>),
        source_is_none(None::<RecvError>),
        source_is_none(None::<TryRecvError>),
        source_is_none(None::<RecvTimeoutError>),
    );
}

fn traits() {
    let value: &dyn Visible = &Holder(7_u8);
    let none: Option<Unbounded<String>> = None;
    println!(
        "{} {} {} {} {}",
        <() as Concrete>::value(),
        identity(String::from("default")),
        read_item(Holder(String::from("held"))),
        value.value(),
        none.is_some()
    );
    println!("combined layout {}", Holder(3_u32).combined_layout::<u64>());
    let triple = Triple(1_u8, 2_u16, 3_u32);
    let pair: <Triple<u8, u16, u32> as Pairing<u8>>::Pair<char> = (triple.0, 'x');
    println!(
        "{pair:?} {} {} {} {} {}",
        triple.1,
        triple.2,
        pair_size::<Triple<u8, u16, u32>, u8>(),
        layout_through(&triple),
        triple.pair_layout::<u32>()
    );
    let tagged = Tagged(String::from("name"), 4_u8);
    let labelled = labelled_pair(&tagged, 'x');
    let copy = labelled.clone();
    println!(
        "{labelled:?} {copy:?} {} {}",
        tagged.1,
        labelled_size::<Tagged<u16, u8>, u16>()
    );
    println!(
        "{} {:?}",
        label::<u8>(),
        Sorter::<u8>::sorted(vec![3_u8, 1, 2])
    );
    let original = Rc::new(9u32);
    let shown: Box<dyn Debug> = Box::new(original.clone());
    println!("{shown:?} owners {}", Rc::strong_count(&original));
    drop(shown);
    let counted_source = Rc::new(11u32);
    let counted: Rc<dyn Debug> = counted_source.clone();
    let fielded_source = Rc::new(Wrapped(13u32));
    let fielded: Rc<Wrapped<dyn Debug>> = fielded_source.clone();
    println!(
        "owners {} {} {}",
        Rc::strong_count(&original),
        Rc::strong_count(&counted_source),
        Rc::strong_count(&fielded_source)
    );
    drop((counted, fielded));
    println!(
        "owners {} {}",
        Rc::strong_count(&counted_source),
        Rc::strong_count(&fielded_source)
    );
}

fn tracked_objects() {
    let tracked = #[track_caller]
    |value: u8| println!("tracked {value} at line {}", Location::caller().line());
    let boxed: Box<dyn Fn(u8)> = Box::new(tracked);
    boxed(3);
    boxed_of(tracked)(4);
    boxed_of(|value| println!("plain {value}"))(5);
    called_through(&tracked);
    called_through(&|value| println!("plain {value}"));
}

pub fn main() {
    witnesses();
    traits();
    tracked_objects();
}
