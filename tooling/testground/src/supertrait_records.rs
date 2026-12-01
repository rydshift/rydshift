//! Covers: fixtures::standard_supertraits, fixtures::operator_supertraits,
//! fixtures::supertrait_names.
//!
//! The record of each supertrait: the standard library's at several arguments in one trait, of
//! generic code, an associated type's bound, a default method and a blanket impl, what generic
//! code drops of `ToOwned`, views of an object, and supertraits of one name.

use std::fmt::Debug;
use std::iter::{Product, Sum};
use std::ops::{Add, AddAssign, Bound, Index, RangeBounds};
use std::str::FromStr;

#[derive(Debug, Clone, Default)]
struct Count(u32);

trait Made:
    From<u8>
    + From<bool>
    + Into<u32>
    + TryFrom<char, Error = String>
    + TryInto<i8, Error = bool>
    + FromStr<Err = u8>
    + Extend<u8>
    + Extend<bool>
    + Sum<u8>
    + Sum<bool>
    + Product<u8>
    + FromIterator<u8>
    + FromIterator<bool>
    + Add<u8, Output = u32>
    + Add<bool, Output = i64>
    + AddAssign<u8>
    + AddAssign<bool>
    + PartialEq<u8>
    + PartialEq<bool>
    + Default
    + Clone
    + Debug
{
    fn three() -> Self {
        Self::from(3)
    }
}

impl From<u8> for Count {
    fn from(value: u8) -> Self {
        Count(u32::from(value))
    }
}

impl From<bool> for Count {
    fn from(value: bool) -> Self {
        Count(if value { 100 } else { 200 })
    }
}

impl From<Count> for u32 {
    fn from(value: Count) -> u32 {
        value.0
    }
}

impl TryFrom<char> for Count {
    type Error = String;

    fn try_from(value: char) -> Result<Count, String> {
        value
            .to_digit(10)
            .map(Count)
            .ok_or_else(|| format!("no digit {value}"))
    }
}

impl TryFrom<Count> for i8 {
    type Error = bool;

    fn try_from(value: Count) -> Result<i8, bool> {
        if value.0 == 1 { Err(true) } else { Ok(-1) }
    }
}

impl FromStr for Count {
    type Err = u8;

    fn from_str(text: &str) -> Result<Count, u8> {
        if text.is_empty() {
            Err(9)
        } else {
            Ok(Count(40))
        }
    }
}

impl Extend<u8> for Count {
    fn extend<Items: IntoIterator<Item = u8>>(&mut self, items: Items) {
        self.0 += items.into_iter().map(u32::from).sum::<u32>();
    }
}

impl Extend<bool> for Count {
    fn extend<Items: IntoIterator<Item = bool>>(&mut self, items: Items) {
        for item in items {
            self.0 += if item { 100 } else { 1000 };
        }
    }
}

impl Sum<u8> for Count {
    fn sum<Items: Iterator<Item = u8>>(items: Items) -> Count {
        Count(items.map(u32::from).sum())
    }
}

impl Sum<bool> for Count {
    fn sum<Items: Iterator<Item = bool>>(items: Items) -> Count {
        Count(items.map(|item| if item { 10 } else { 1 }).sum())
    }
}

impl Product<u8> for Count {
    fn product<Items: Iterator<Item = u8>>(items: Items) -> Count {
        Count(items.map(u32::from).product())
    }
}

impl FromIterator<u8> for Count {
    fn from_iter<Items: IntoIterator<Item = u8>>(items: Items) -> Count {
        Count(items.into_iter().map(u32::from).max().unwrap_or(0))
    }
}

impl FromIterator<bool> for Count {
    fn from_iter<Items: IntoIterator<Item = bool>>(items: Items) -> Count {
        Count(items.into_iter().map(|_| 1).sum())
    }
}

impl Add<u8> for Count {
    type Output = u32;

    fn add(self, other: u8) -> u32 {
        self.0 + u32::from(other)
    }
}

impl Add<bool> for Count {
    type Output = i64;

    fn add(self, other: bool) -> i64 {
        if other { -1 } else { i64::from(self.0) }
    }
}

impl AddAssign<u8> for Count {
    fn add_assign(&mut self, other: u8) {
        self.0 += u32::from(other);
    }
}

impl AddAssign<bool> for Count {
    fn add_assign(&mut self, other: bool) {
        self.0 += if other { 1000 } else { 0 };
    }
}

impl PartialEq<u8> for Count {
    fn eq(&self, other: &u8) -> bool {
        self.0 == u32::from(*other)
    }
}

impl PartialEq<bool> for Count {
    fn eq(&self, other: &bool) -> bool {
        *other
    }
}

impl Made for Count {}

fn made<Value: Made>() {
    let mut value = Value::from(4);
    value.extend([1u8, 2]);
    value.extend([true, false]);
    value += 3u8;
    value += true;
    println!("{value:?} {} {}", value == 5u8, value.eq(&true));
    println!("{} {}", value.clone() + 1u8, value.clone() + false);
    let whole: u32 = value.into();
    let narrow: Result<i8, bool> = Value::from(1).try_into();
    println!(
        "{whole} {narrow:?} {:?} {:?}",
        Value::from(true),
        Value::three()
    );
    println!("{:?} {:?}", Value::try_from('7'), Value::try_from('x'));
    println!(
        "{:?} {:?} {:?}",
        Value::from_str("a"),
        "".parse::<Value>(),
        Value::default()
    );
    let summed: Value = [1u8, 2, 3].into_iter().sum();
    let flagged: Value = [true, false].into_iter().sum();
    let multiplied: Value = [2u8, 5].into_iter().product();
    let largest: Value = [7u8, 3].into_iter().collect();
    let counted: Value = [true, true, false].into_iter().collect();
    println!("{summed:?} {flagged:?} {multiplied:?} {largest:?} {counted:?}");
}

trait Wrapped: From<u8> {
    fn wrapped(self) -> u32;
}

impl<Value: Made> Wrapped for Value {
    fn wrapped(self) -> u32 {
        let own: u32 = self.into();
        let three: u32 = Value::three().into();
        own + three
    }
}

fn wrap<Value: Wrapped>() -> u32 {
    Value::from(9).wrapped()
}

trait Source {
    type Made: From<u8> + From<bool> + Into<u32>;
    type Text: ToOwned + ?Sized;

    fn text(&self) -> &Self::Text;
}

struct Fixed;

impl Source for Fixed {
    type Made = Count;
    type Text = str;

    fn text(&self) -> &str {
        "fixed"
    }
}

fn sourced<Value: Source>(value: &Value) -> (u32, u32, <Value::Text as ToOwned>::Owned) {
    let kept = value.text().to_owned();
    drop(value.text().to_owned());
    (
        Value::Made::from(4u8).into(),
        Value::Made::from(true).into(),
        kept,
    )
}

trait Snake: ToOwned {
    fn snake(&self) -> Self::Owned;
}

impl Snake for str {
    fn snake(&self) -> String {
        self.to_lowercase()
    }
}

fn snaked<Value: Snake + ?Sized>(value: &Value) -> (Value::Owned, Value::Owned) {
    (value.to_owned(), value.snake())
}

trait Pairs<Other: Clone>: Clone {
    fn pairs(&self, other: &Other) -> (Self, Other)
    where
        Self: Sized,
    {
        (self.clone(), other.clone())
    }
}

#[derive(Debug)]
struct Soft(u32);

impl Clone for Soft {
    fn clone(&self) -> Soft {
        println!("soft");
        Soft(self.0 + 10)
    }
}

impl Pairs<Soft> for Count {}

trait Looked: Index<u8, Output = u8> + Index<bool, Output = str> {}

struct Pair(u8, u8);

impl Index<u8> for Pair {
    type Output = u8;

    fn index(&self, place: u8) -> &u8 {
        if place == 0 { &self.0 } else { &self.1 }
    }
}

impl Index<bool> for Pair {
    type Output = str;

    fn index(&self, flag: bool) -> &str {
        if flag { "yes" } else { "no" }
    }
}

impl Looked for Pair {}

fn looked<Value: Looked>(value: &Value) {
    println!("{} {}", value[1u8], &value[true]);
}

trait Holder {
    type Held: Looked;

    fn held(self) -> Self::Held;
}

impl Holder for u8 {
    type Held = Pair;

    fn held(self) -> Pair {
        Pair(self, self + 1)
    }
}

fn holder<Value: Holder>(value: Value) {
    let held = value.held();
    looked(&held);
    println!("{} {}", held[0u8], &held[false]);
}

trait Span: RangeBounds<u32> {
    fn has(&self, value: u32) -> bool {
        self.contains(&value)
    }
}

impl Span for std::ops::Range<u32> {}

struct Own;

impl RangeBounds<u32> for Own {
    fn start_bound(&self) -> Bound<&u32> {
        Bound::Included(&3)
    }

    fn end_bound(&self) -> Bound<&u32> {
        Bound::Unbounded
    }
}

impl Span for Own {}

fn span<Value: Span>(value: &Value) {
    println!("{} {:?}", value.has(2), value.start_bound());
}

trait Named: AsRef<[u8]> {}

trait Text: Named + AsRef<str> {}

struct Words(String, Vec<u8>);

impl AsRef<str> for Words {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl AsRef<[u8]> for Words {
    fn as_ref(&self) -> &[u8] {
        &self.1
    }
}

impl Named for Words {}

impl Text for Words {}

fn bytes<Value: AsRef<[u8]> + ?Sized>(value: &Value) -> usize {
    value.as_ref().len()
}

fn text<Value: AsRef<str> + ?Sized>(value: &Value) -> usize {
    value.as_ref().len()
}

mod first {
    pub trait Conv {
        fn shared(&self) -> u8;
    }
}

mod second {
    pub trait Conv {
        fn shared(&self) -> u16;
    }
}

trait Show: first::Conv + second::Conv {}

impl first::Conv for Fixed {
    fn shared(&self) -> u8 {
        3
    }
}

impl second::Conv for Fixed {
    fn shared(&self) -> u16 {
        4
    }
}

impl Show for Fixed {}

fn show<Value: Show + ?Sized>(value: &Value) {
    println!(
        "{} {}",
        first::Conv::shared(value),
        second::Conv::shared(value)
    );
}

pub fn main() {
    made::<Count>();
    println!(
        "{} {:?} {:?}",
        wrap::<Count>(),
        sourced(&Fixed),
        snaked("AbC")
    );
    let (count, soft) = Count(1).pairs(&Soft(2));
    println!("{count:?} {soft:?} {}", soft.0);
    looked(&Pair(1, 2));
    holder(6u8);
    span(&(1..5));
    span(&Own);
    let object: &dyn Text = &Words("hello".to_owned(), vec![7; 2]);
    let upcast: &dyn Named = object;
    println!("{} {} {}", bytes(object), text(object), bytes(upcast));
    show(&Fixed);
    let object: &dyn Show = &Fixed;
    show(object);
    let upcast: &dyn second::Conv = object;
    println!("{}", upcast.shared());
}
