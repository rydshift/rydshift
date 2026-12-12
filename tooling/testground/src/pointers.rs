//! Covers: fixtures::smart_pointers, fixtures::boxes, fixtures::cows, fixtures::cow_text,
//! fixtures::pointer_identity.
//! What points at a value: recursive types through `Box` (a list, an expression, a search tree
//! rebuilt by moving out of its box), a value read and written through one, what a box forwards
//! to its value; `Rc` counts, `Weak` lifecycles, `Cell` and `RefCell`; a `Deref` of the crate's;
//! and `Cow` of text, slices, a struct and a crate type with its own owned form, telling
//! borrowed from owned, `to_mut` cloning once and `into_owned`.

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::fmt::{self, Debug, Display};
use std::ops::Deref;
use std::rc::{Rc, Weak};
use std::sync::Arc;

use crate::kit::Loud;

#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

fn list(values: &[i32]) -> List {
    values.iter().rev().fold(List::Nil, |built, value| {
        List::Cons(*value, Box::new(built))
    })
}

impl List {
    fn sum(&self) -> i32 {
        match self {
            Self::Cons(value, rest) => value + rest.sum(),
            Self::Nil => 0,
        }
    }
}

#[derive(Debug)]
enum Expression {
    Value(i32),
    Add(Box<Expression>, Box<Expression>),
    Multiply(Box<Expression>, Box<Expression>),
}

impl Expression {
    fn eval(&self) -> i32 {
        match self {
            Self::Value(value) => *value,
            Self::Add(left, right) => left.eval() + right.eval(),
            Self::Multiply(left, right) => left.eval() * right.eval(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Tree {
    value: i32,
    left: Option<Box<Tree>>,
    right: Option<Box<Tree>>,
}

fn insert(tree: Option<Box<Tree>>, value: i32) -> Option<Box<Tree>> {
    match tree {
        None => Some(Box::new(Tree {
            value,
            left: None,
            right: None,
        })),
        Some(node) => {
            let Tree {
                value: here,
                left,
                right,
            } = *node;
            let (left, right) = if value < here {
                (insert(left, value), right)
            } else {
                (left, insert(right, value))
            };
            Some(Box::new(Tree {
                value: here,
                left,
                right,
            }))
        }
    }
}

fn in_order(tree: &Option<Box<Tree>>, into: &mut Vec<i32>) {
    if let Some(node) = tree {
        in_order(&node.left, into);
        into.push(node.value);
        in_order(&node.right, into);
    }
}

struct Name(String);

impl Deref for Name {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

struct Holder {
    held: Box<Loud>,
}

fn consume(holder: Holder) {
    println!("consume {}", holder.held.0);
}

fn shared_mutation() -> (i32, usize) {
    let shared = Rc::new(RefCell::new(1));
    let clone = Rc::clone(&shared);
    *clone.borrow_mut() += 4;
    let value = *shared.borrow();
    (value, Rc::strong_count(&shared))
}

fn weak_lifecycle() -> (bool, bool) {
    let weak: Weak<i32>;
    let before;
    {
        let strong = Rc::new(7);
        weak = Rc::downgrade(&strong);
        before = weak.upgrade().is_some();
    }
    (before, weak.upgrade().is_some())
}

fn boxes() {
    for length in [0, 3, 5] {
        println!(
            "list sum {length} = {}",
            list(&(1..=length).collect::<Vec<i32>>()).sum()
        );
    }
    println!("{:?}", list(&[1, 2]));
    let expression = Expression::Multiply(
        Box::new(Expression::Add(
            Box::new(Expression::Value(1)),
            Box::new(Expression::Value(2)),
        )),
        Box::new(Expression::Value(4)),
    );
    println!("{expression:?} = {}", expression.eval());
    let mut tree = None;
    for value in [5, 2, 8, 1, 9, 3] {
        tree = insert(tree, value);
    }
    let mut ordered = Vec::new();
    in_order(&tree, &mut ordered);
    println!("in order {ordered:?} clone equal {}", tree.clone() == tree);
    let mut counter = Box::new(5);
    *counter += 10;
    *counter = -*counter;
    let original = Box::new(vec![1, 2]);
    let mut cloned = original.clone();
    cloned.push(3);
    println!("{counter} {original:?} {cloned:?}");
    println!(
        "{:?} {} {:#?}",
        Box::new(Some(3)),
        Box::new(7),
        Box::new((1, 'a'))
    );
    println!(
        "{} {} {:?}",
        Box::new(1) < Box::new(2),
        Box::new(4) == Box::new(4),
        Box::new(3).cmp(&Box::new(9))
    );
    let nested: Box<Box<i32>> = Box::new(Box::new(-1));
    let boxed = Box::new(String::from("hello"));
    println!(
        "nested {nested} {} {} {}",
        **nested + 1,
        boxed.len(),
        boxed.starts_with('h')
    );
    let first = Box::new(Loud("box first"));
    {
        let _inner = Box::new(Loud("box inner"));
    }
    consume(Holder {
        held: Box::new(Loud("box consumed")),
    });
    let pair = (Box::new(Loud("box left")), Box::new(Loud("box right")));
    println!("{} {} {}", first.0, pair.0.0, pair.1.0);
}

/// What a box held, leaked: a value, an object, a slice, a vector and a function, each borrowed for good
/// and written through the borrow, which nothing drops.
fn leaked() {
    let count: &'static mut u32 = Box::leak(Box::new(4));
    *count += 1;
    let again: &u32 = count;
    println!("leaked {again}");
    let words: &'static mut Vec<&str> = Box::leak(Box::new(vec!["a"]));
    words.push("b");
    println!("leaked {words:?}");
    let slice: &'static mut [u8] = Box::leak(vec![3_u8, 1, 2].into_boxed_slice());
    slice.sort_unstable();
    if let Some(first) = slice.first_mut() {
        *first = 9;
    }
    println!("leaked {slice:?}");
    let vector: &'static mut [u8] = vec![5_u8, 4].leak();
    vector.sort_unstable();
    println!("leaked {vector:?}");
    let mut calls = 0_u32;
    let counting: &mut dyn FnMut() -> u32 = Box::leak(Box::new(move || {
        calls += 1;
        calls
    }));
    counting();
    println!("leaked {}", counting());
    println!("leaked {}", called_twice(counting));
}

/// Calls a function twice through a borrow of it, which a call hands as a reborrow.
fn called_twice(function: &mut dyn FnMut() -> u32) -> u32 {
    function();
    function()
}

fn counted() {
    for _ in 0..2 {
        println!("shared mutation {:?}", shared_mutation());
    }
    let shared = Rc::new(10);
    let clone = Rc::clone(&shared);
    println!("strong {}", Rc::strong_count(&shared));
    drop(clone);
    println!(
        "strong {} weak lifecycle {:?}",
        Rc::strong_count(&shared),
        weak_lifecycle()
    );
    let cell = Cell::new(3);
    cell.set(8);
    let borrowed = RefCell::new(vec![1, 2]);
    borrowed.borrow_mut().push(3);
    let vector = Rc::new(vec![1, 2, 3]);
    let name = Name("Rydshift".to_owned());
    println!(
        "{} {:?} {} {} {} {}",
        cell.get(),
        borrowed.borrow(),
        vector.len(),
        vector.contains(&2),
        name.len(),
        name.to_uppercase()
    );
    let first = Rc::new(5);
    let same = Rc::clone(&first);
    let equal = Rc::new(5);
    let atomic = Arc::new("text".to_owned());
    let copy = Arc::clone(&atomic);
    println!(
        "{} {} {} {} {}",
        Rc::ptr_eq(&first, &same),
        Rc::ptr_eq(&first, &equal),
        first == equal,
        Arc::ptr_eq(&atomic, &copy),
        Arc::ptr_eq(&atomic, &Arc::new("text".to_owned()))
    );
    drop(copy);
    println!("{}", Arc::strong_count(&atomic));
}

#[derive(Clone, Debug, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

impl Display for Point {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "({}, {})", self.x, self.y)
    }
}

#[derive(Debug, PartialEq)]
struct Label(String);

#[derive(Debug, PartialEq)]
struct OwnedLabel(Label);

impl ToOwned for Label {
    type Owned = OwnedLabel;

    fn to_owned(&self) -> OwnedLabel {
        println!("own {}", self.0);
        OwnedLabel(Label(self.0.clone()))
    }
}

impl std::borrow::Borrow<Label> for OwnedLabel {
    fn borrow(&self) -> &Label {
        println!("borrow {}", self.0.0);
        &self.0
    }
}

trait Described {
    fn kind(&self) -> &'static str;

    fn shown(&self) -> String;
}

impl<B: ?Sized + ToOwned + Debug> Described for Cow<'_, B>
where
    B::Owned: Debug,
{
    fn kind(&self) -> &'static str {
        match self {
            Cow::Borrowed(_) => "borrowed",
            Cow::Owned(_) => "owned",
        }
    }

    fn shown(&self) -> String {
        format!("{} {self:?}", self.kind())
    }
}

fn room(text: Cow<'_, str>) -> usize {
    match text {
        Cow::Borrowed(borrowed) => borrowed.len(),
        Cow::Owned(owned) => owned.capacity(),
    }
}

fn cows() {
    let listed = vec![String::from("a"), String::from("b")];
    let borrowed: Cow<'_, [String]> = Cow::Borrowed(&listed);
    let owned: Cow<'_, [String]> = Cow::Owned(vec![String::from("c")]);
    println!(
        "{} {} {}",
        borrowed.shown(),
        owned.shown(),
        borrowed == Cow::<[String]>::Owned(listed.clone())
    );
    let mut changed = borrowed.clone();
    changed.to_mut().push(String::from("z"));
    println!("{} {changed:?} {listed:?}", changed.kind());
    let point = Point { x: 1, y: 2 };
    let cow: Cow<'_, Point> = Cow::Borrowed(&point);
    let mut moved = cow.clone();
    moved.to_mut().x = 10;
    println!(
        "{cow} {cow:?} {} {moved} {point} {} {:?}",
        cow.x + cow.y,
        moved.kind(),
        cow.clone().into_owned()
    );
    let kept = vec![4u8];
    let empty: Cow<'_, [u8]> = Cow::default();
    println!(
        "{} {} {} {} {empty:?}",
        Cow::from(&[1u8, 2][..]).kind(),
        Cow::<[u8]>::from(vec![3u8]).kind(),
        Cow::from(&kept).kind(),
        empty.kind()
    );
    let held = [Loud("cow kept")];
    {
        let made = Cow::<[Loud]>::Borrowed(&held).into_owned();
        println!("made {}", made.len());
    }
    {
        let mut owning: Cow<'_, [Loud]> = Cow::Borrowed(&held);
        owning.to_mut();
        owning.to_mut();
        println!("owning {}", owning.kind());
    }
    let label = Label(String::from("lent"));
    let mut custom: Cow<'_, Label> = Cow::Borrowed(&label);
    custom.to_mut().0.0.push('!');
    println!(
        "{} {custom:?} {:?}",
        custom.0,
        Cow::Borrowed(&label).into_owned()
    );
    let held_label: Cow<'_, Label> = Cow::Owned(OwnedLabel(Label(String::from("held"))));
    println!("{}", held_label.0);
}

fn cow_text() {
    let clean = String::from_utf8_lossy(b"clean");
    let lossy = String::from_utf8_lossy(&[b'a', 0xFF, b'b']);
    println!(
        "{} {} {clean} {lossy} {clean:?} {lossy:?}",
        clean.kind(),
        lossy.kind()
    );
    let mut text: Cow<'_, str> = Cow::Borrowed("abc");
    println!(
        "{} {} {} {}",
        text.kind(),
        text.len(),
        text == "abc",
        "abc" == text
    );
    text.to_mut().push_str("def");
    let named = String::from("abcdef");
    println!(
        "{} {text} {} {} {}",
        text.kind(),
        text.to_uppercase(),
        text.clone() == named,
        named == text
    );
    let lent: &str = "abcdef";
    println!("{} {} {}", lent == named, *lent == named, named == lent);
    println!(
        "{} {}",
        room(Cow::Owned(String::with_capacity(10))),
        room(Cow::Borrowed("xyz"))
    );
    let maybe: Option<Cow<'_, str>> = Some(Cow::Borrowed("maybe"));
    let missing: Option<Cow<'_, str>> = None;
    let made: String = Cow::Borrowed("made").into_owned();
    println!(
        "{:?} {:?} {made} {}",
        maybe.as_deref(),
        missing.as_deref(),
        made.capacity()
    );
    let words: Vec<Cow<'_, str>> = ["a", "bc"].into_iter().map(Cow::Borrowed).collect();
    let owned_words: Vec<Cow<'_, str>> = vec![String::from("def")]
        .into_iter()
        .map(Cow::Owned)
        .collect();
    println!(
        "{words:?} {owned_words:?} {}",
        words
            .iter()
            .chain(&owned_words)
            .map(|word| word.len())
            .sum::<usize>()
    );
    let kept = String::from("kept");
    println!(
        "{} {} {}",
        Cow::from("from").kind(),
        Cow::<str>::from(String::from("string")).kind(),
        Cow::from(&kept).kind()
    );
}

pub fn main() {
    boxes();
    leaked();
    counted();
    cows();
    cow_text();
}

pub fn panic_case_refcell_double_borrow() {
    let value = RefCell::new(1);
    let _first = value.borrow_mut();
    let _second = value.borrow_mut();
}

pub fn panic_case_boxed_value_while_unwinding() {
    let _guard = Box::new(Loud("guard"));
    let boxed = Box::new(3);
    if *boxed == 3 {
        panic!("boxed {boxed}");
    }
}
