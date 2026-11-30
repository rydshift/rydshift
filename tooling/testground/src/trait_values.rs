//! Covers: fixtures::phantom_markers, fixtures::phantom_names, fixtures::trait_protocol_names,
//! fixtures::trait_callable_parameter, fixtures::std_runtime_traits,
//! fixtures::pinned_object_receivers, fixtures::to_owned_associated_bound, fixtures::trait_bounds,
//! fixtures::std_format_objects, fixtures::specialized_inherent.
//! Values that traits carry: `PhantomData`'s `Debug` with the name of the type it marks, rustc's
//! name, concrete and through a type parameter; trait names that clash with the generated
//! protocol's; a callable trait parameter owning drop glue; `Arguments`, `Location` and `Waker`
//! through bounds; pinned receivers of a trait object; `ToOwned` with the crate's `Borrow`; every
//! formatting trait as an object; inherent impls at a concrete argument with their constants.

use std::borrow::{Borrow, Cow};
use std::fmt::{Arguments, Binary, Debug, Display, LowerExp, LowerHex, Octal, UpperExp, UpperHex};
use std::marker::PhantomData;
use std::ops::Add;
use std::panic::Location;
use std::pin::Pin;
use std::task::Waker;

use crate::kit::Loud;

#[derive(Clone, Copy, Debug)]
struct Marker;

#[derive(Clone, Copy, Debug)]
struct Tagged<T> {
    id: u8,
    marker: PhantomData<T>,
}

/// A value kept on the thread that made it by a marker of a raw pointer, which holds none.
#[derive(Clone, Debug, PartialEq)]
struct Local {
    id: u8,
    local: PhantomData<*const ()>,
}

/// A type with no value, which is copied as any other.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Never {}

fn never() -> Option<Never> {
    None
}

fn kept(id: u8) -> Local {
    Local {
        id,
        local: PhantomData,
    }
}

fn marked<T>(marker: PhantomData<T>) -> String {
    format!("{marker:?}")
}

fn tagged<T>(id: u8) -> Tagged<T> {
    Tagged {
        id,
        marker: PhantomData,
    }
}

fn nested<T>() -> String {
    marked::<Vec<T>>(PhantomData)
}

fn phantoms() {
    println!(
        "{:?} {:?} {:?}",
        PhantomData::<u8>, PhantomData::<String>, PhantomData::<Vec<Option<i32>>>
    );
    println!(
        "{:?} {:?} {:?} {:?}",
        PhantomData::<&str>,
        PhantomData::<(u8, char)>,
        PhantomData::<[u16; 3]>,
        PhantomData::<Marker>
    );
    let marked_copy = tagged::<Marker>(7);
    let copied = marked_copy;
    println!("{marked_copy:?} {}", copied.id);
    println!("{marked_copy:#?}");
    println!("[{:>40?}] {:?}", PhantomData::<Marker>, Some(copied.marker));
    println!(
        "{} {} {}",
        marked::<u8>(PhantomData),
        marked::<String>(PhantomData),
        marked::<Option<(u8, &str)>>(PhantomData)
    );
    let three = tagged::<i64>(3);
    println!(
        "{three:?} {} {:?} {}",
        three.id,
        Tagged::<char> {
            id: 1,
            marker: PhantomData
        },
        nested::<u16>()
    );
    let local = kept(4);
    let _ = local.local;
    println!("{local:?} {} {}", local.id, local.clone() == kept(5));
}

fn uninhabited() {
    let none = never();
    let again = none;
    println!("{none:?} {again:?} {}", copied(none) == cloned(&again));
}

trait Generic<Value> {
    fn next(value: Value) -> Value;
}

impl Generic<u8> for () {
    fn next(value: u8) -> u8 {
        value + 1
    }
}

trait Associated {
    type Value;

    fn value() -> Self::Value;
}

impl Associated for () {
    type Value = u8;

    fn value() -> Self::Value {
        2
    }
}

trait Apply<Function>
where
    Function: Fn(i32) -> i32,
{
    fn apply(function: Function) -> i32 {
        function(1)
    }
}

impl<Function> Apply<Function> for () where Function: Fn(i32) -> i32 {}

trait Mathy<T>
where
    T: Add<Output = T> + Copy + Debug,
{
    fn add_three(first: T, second: T, third: T) -> T {
        first + second + third
    }
}

impl<T: Add<Output = T> + Copy + Debug> Mathy<T> for () {}

fn apply<F: Fn(i32) -> i32>(function: F, value: i32) -> i32 {
    function(value)
}

fn twice<F: FnMut() -> i32>(mut next: F) -> i32 {
    next() + next()
}

fn protocols() {
    println!(
        "{} {} {}",
        <() as Generic<u8>>::next(1),
        <() as Associated>::value(),
        <() as Apply<_>>::apply(|value| value + 2)
    );
    let held = Loud("callable capture");
    println!(
        "{}",
        <() as Apply<_>>::apply(move |value| {
            println!("call {}", held.name());
            value + 3
        })
    );
    let mut count = 0;
    println!(
        "{} {} {}",
        <() as Mathy<i32>>::add_three(1, 2, 3),
        apply(|value| value * 2, 21),
        twice(|| {
            count += 1;
            count
        })
    );
    let mut step = {
        let mut total = 0;
        move || {
            total += 5;
            total
        }
    };
    println!("{} {} {}", step(), step(), String::from("a") + "b");
}

fn cloned<T: Clone>(value: &T) -> T {
    value.clone()
}

fn copied<T: Copy>(value: T) -> T {
    value
}

fn show<T: Debug + Display>(value: T) {
    println!("{value:?} | {value}");
}

fn show_arguments(value: Arguments<'_>) {
    show(copied(value));
    show(cloned(&value));
}

#[track_caller]
fn show_location() {
    let location = Location::caller();
    show(copied(location));
    show(cloned(&location));
}

trait Step: Unpin {
    fn step(self: Pin<&mut Self>) -> u32;
    fn peek(self: Pin<&Self>) -> u32;
    fn finish(self: Pin<Box<Self>>) -> u32;
}

struct Counter(u32);

impl Drop for Counter {
    fn drop(&mut self) {
        println!("drop counter at {}", self.0);
    }
}

impl Step for Counter {
    fn step(mut self: Pin<&mut Self>) -> u32 {
        self.0 += 1;
        self.0
    }

    fn peek(self: Pin<&Self>) -> u32 {
        self.0 * 10
    }

    fn finish(self: Pin<Box<Self>>) -> u32 {
        println!("finishing at {}", self.0);
        self.0 + 100
    }
}

fn runtime_values() {
    show_arguments(format_args!("fixed"));
    show_arguments(format_args!("value {}", 7));
    show_location();
    cloned(Waker::noop()).wake_by_ref();
    let mut boxed: Pin<Box<dyn Step>> = Box::pin(Counter(0));
    println!("{} {}", boxed.as_mut().step(), boxed.as_mut().step());
    let shared: &dyn Step = &Counter(7);
    println!("{} {}", Pin::new(shared).peek(), boxed.finish());
}

struct Borrowed(u8);

struct Owned(Borrowed);

impl Borrow<Borrowed> for Owned {
    fn borrow(&self) -> &Borrowed {
        if self.0.0 == 0 {
            panic!("borrow failed");
        }
        &self.0
    }
}

impl ToOwned for Borrowed {
    type Owned = Owned;

    fn to_owned(&self) -> Owned {
        Owned(Borrowed(self.0 + 1))
    }
}

fn borrowed<Value: ToOwned + ?Sized>(owned: &Value::Owned) -> &Value {
    owned.borrow()
}

fn made<Value: ToOwned + ?Sized>(value: &Value) -> Value::Owned {
    value.to_owned()
}

fn octal<Value: Octal + ?Sized>(value: &Value) -> String {
    format!("{value:o}")
}

fn lower_hex<Value: LowerHex + ?Sized>(value: &Value) -> String {
    format!("{value:x}")
}

fn upper_hex<Value: UpperHex + ?Sized>(value: &Value) -> String {
    format!("{value:X}")
}

fn binary<Value: Binary + ?Sized>(value: &Value) -> String {
    format!("{value:b}")
}

fn lower_exp<Value: LowerExp + ?Sized>(value: &Value) -> String {
    format!("{value:e}")
}

fn upper_exp<Value: UpperExp + ?Sized>(value: &Value) -> String {
    format!("{value:E}")
}

struct Selected<T>(T);

struct ConstSelected<const VALUE: usize>;

impl Selected<u8> {
    const INCREMENT: u8 = 3;

    fn incremented(self) -> u8 {
        self.0.checked_add(Self::INCREMENT).unwrap_or(0)
    }
}

impl Selected<u16> {
    const INCREMENT: u16 = 4;

    fn incremented(self) -> u16 {
        self.0.checked_add(Self::INCREMENT).unwrap_or(0)
    }
}

impl ConstSelected<1> {
    const OUTPUT: usize = 10;

    fn output() -> usize {
        Self::OUTPUT
    }
}

impl ConstSelected<2> {
    const OUTPUT: usize = 20;

    fn output() -> usize {
        Self::OUTPUT
    }
}

fn owned_and_selected() {
    let local = made(&Borrowed(4));
    println!(
        "{} {} {}",
        borrowed::<str>(&String::from("owned")),
        local.0.0,
        borrowed::<Borrowed>(&local).0
    );
    let octal_object: Box<dyn Octal> = Box::new(10_u8);
    let lower_hex_object: Box<dyn LowerHex> = Box::new(26_u8);
    let upper_hex_object: Box<dyn UpperHex> = Box::new(26_u8);
    let binary_object: Box<dyn Binary> = Box::new(10_u8);
    let lower_exp_object: Box<dyn LowerExp> = Box::new(12.5_f64);
    let upper_exp_object: Box<dyn UpperExp> = Box::new(12.5_f64);
    println!(
        "{} {} {} {}",
        octal(&*octal_object),
        lower_hex(&*lower_hex_object),
        upper_hex(&*upper_hex_object),
        binary(&*binary_object)
    );
    println!(
        "{} {}",
        lower_exp(&*lower_exp_object),
        upper_exp(&*upper_exp_object)
    );
    let incremented: fn(Selected<u8>) -> u8 = Selected::<u8>::incremented;
    println!(
        "{} {} {} {}",
        Selected(4_u8).incremented(),
        Selected::<u8>::INCREMENT,
        incremented(Selected(5)),
        Selected(6_u16).incremented()
    );
    println!(
        "{} {} {} {}",
        ConstSelected::<1>::output(),
        ConstSelected::<1>::OUTPUT,
        ConstSelected::<2>::output(),
        ConstSelected::<2>::OUTPUT
    );
}

pub fn main() {
    phantoms();
    uninhabited();
    protocols();
    runtime_values();
    owned_and_selected();
}

pub fn panic_case_local_borrow() {
    let cow: Cow<'_, Borrowed> = Cow::Owned(Owned(Borrowed(0)));
    let _ = &*cow;
}
