//! Covers: fixtures::async_borrowed_locals, fixtures::made_reference_objects.
//!
//! Vectors and strings lent mutably by generic code to the code that names them, through fields,
//! options, collections, traits, trait objects, futures and functions held as values, and the
//! locals an async block borrows of the code around it.

use std::collections::{BTreeMap, VecDeque};
use std::future::Future;
use std::ops::{Deref, DerefMut, Index, IndexMut};
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

struct Grid<Value> {
    cells: Vec<Value>,
}

impl<Value> Index<usize> for Grid<Value> {
    type Output = Value;

    fn index(&self, index: usize) -> &Value {
        &self.cells[index]
    }
}

impl<Value> IndexMut<usize> for Grid<Value> {
    fn index_mut(&mut self, index: usize) -> &mut Value {
        &mut self.cells[index]
    }
}

#[derive(Debug)]
struct Guard<Value> {
    held: Value,
}

impl<Value> Deref for Guard<Value> {
    type Target = Value;

    fn deref(&self) -> &Value {
        &self.held
    }
}

impl<Value> DerefMut for Guard<Value> {
    fn deref_mut(&mut self) -> &mut Value {
        &mut self.held
    }
}

impl<Value> AsMut<Value> for Guard<Value> {
    fn as_mut(&mut self) -> &mut Value {
        &mut self.held
    }
}

trait Keep<Value> {
    fn keep(&mut self) -> &mut Value;
    fn maybe(&mut self, give: bool) -> Option<&mut Value>;
    fn change(&mut self, change: &mut dyn FnMut(&mut Value));
    fn take(&mut self, pair: (&mut Value, usize));
}

impl<Value> Keep<Value> for Guard<Value> {
    fn keep(&mut self) -> &mut Value {
        &mut self.held
    }

    fn maybe(&mut self, give: bool) -> Option<&mut Value> {
        give.then_some(&mut self.held)
    }

    fn change(&mut self, change: &mut dyn FnMut(&mut Value)) {
        change(&mut self.held);
    }

    fn take(&mut self, pair: (&mut Value, usize)) {
        for _ in 0..pair.1 {
            std::mem::swap(&mut self.held, pair.0);
        }
    }
}

trait Lend {
    type Lent;

    fn lend(&mut self) -> &mut Self::Lent;
    fn fill(&mut self, with: &mut Self::Lent);
    fn checked(&mut self, give: bool) -> Option<&mut Self::Lent>;
    fn paired<'a>(&'a mut self, pair: (&'a mut Self::Lent, usize)) -> [&'a mut Self::Lent; 2];
}

struct Words {
    words: Vec<String>,
}

impl Lend for Words {
    type Lent = Vec<String>;

    fn lend(&mut self) -> &mut Vec<String> {
        &mut self.words
    }

    fn fill(&mut self, with: &mut Vec<String>) {
        self.words.append(with);
    }

    fn checked(&mut self, give: bool) -> Option<&mut Vec<String>> {
        give.then_some(&mut self.words)
    }

    fn paired<'a>(&'a mut self, pair: (&'a mut Vec<String>, usize)) -> [&'a mut Vec<String>; 2] {
        self.words.truncate(pair.1);
        [&mut self.words, pair.0]
    }
}

impl Lend for Vec<String> {
    type Lent = String;

    fn lend(&mut self) -> &mut String {
        self.push(String::from("lent"));
        &mut self[0]
    }

    fn fill(&mut self, with: &mut String) {
        self.push(std::mem::take(with));
    }

    fn checked(&mut self, give: bool) -> Option<&mut String> {
        if give { self.last_mut() } else { None }
    }

    fn paired<'a>(&'a mut self, pair: (&'a mut String, usize)) -> [&'a mut String; 2] {
        [&mut self[pair.1], pair.0]
    }
}

trait Shelf {
    type Row<Extra>;

    fn row<'row, Extra>(&mut self, row: &'row mut Self::Row<Extra>) -> &'row mut Self::Row<Extra>;
}

struct Rows {
    seen: usize,
}

impl Shelf for Rows {
    type Row<Extra> = Vec<Extra>;

    fn row<'row, Extra>(&mut self, row: &'row mut Vec<Extra>) -> &'row mut Vec<Extra> {
        self.seen += row.len();
        row
    }
}

struct Slot<'a, Value> {
    place: &'a mut Value,
    spare: Option<&'a mut Value>,
}

fn slot<'a, Value>(place: &'a mut Value, spare: &'a mut Value) -> Slot<'a, Value> {
    Slot {
        place,
        spare: Some(spare),
    }
}

fn kept<Value, Keeper: Keep<Value>>(keeper: &mut Keeper, spare: &mut Value) {
    keeper.take((spare, 1));
    if let Some(held) = keeper.maybe(true) {
        std::mem::swap(held, spare);
    }
    keeper.take((itself(spare), 1));
}

fn itself<Value>(value: &mut Value) -> &mut Value {
    value
}

fn lent_of<Lender: Lend>(lender: &mut Lender) -> &mut Lender::Lent {
    lender.lend()
}

fn filled<Lender: Lend>(lender: &mut Lender, with: &mut Lender::Lent) {
    lender.fill(with);
}

fn traded<Lender: Lend<Lent: Default>>(lender: &mut Lender, with: &mut Lender::Lent) {
    std::mem::swap(lender.lend(), with);
    let taken = std::mem::take(with);
    *with = std::mem::replace(lender.lend(), taken);
    std::mem::swap(with, lender.lend());
    std::mem::swap(with, lender.lend());
}

fn shelved<'row, Shelved: Shelf>(
    shelf: &mut Shelved,
    row: &'row mut Shelved::Row<u8>,
) -> &'row mut Shelved::Row<u8> {
    let row = shelf.row(row);
    shelf.row(row)
}

fn swapped<Value>(left: &mut Value, right: &mut Value, held: Value) -> Value {
    let mut held = held;
    std::mem::swap(&mut held, left);
    std::mem::swap(right, &mut held);
    std::mem::swap(left, right);
    held
}

fn checked_pairs<Lender: Lend<Lent: Default>>(lender: &mut Lender, spare: &mut Lender::Lent) {
    if let Some(held) = lender.checked(true) {
        std::mem::swap(held, spare);
    }
    let [left, right] = lender.paired((spare, 1));
    std::mem::swap(left, right);
    *right = Lender::Lent::default();
    lender.fill(spare);
}

fn row_length(rows: &Rows) -> u8 {
    u8::try_from(rows.seen).unwrap_or(u8::MAX)
}

fn both<Value>(pair: &mut (Value, Value)) -> (&mut Value, &mut Value) {
    (&mut pair.0, &mut pair.1)
}

fn tried<Value>(value: &mut Value, good: bool) -> Result<&mut Value, &'static str> {
    if good { Ok(value) } else { Err("refused") }
}

fn taken<Value>(value: Option<&mut Value>, with: Value) -> bool {
    match value {
        Some(value) => {
            *value = with;
            true
        }
        None => false,
    }
}

fn reversed<Value>(values: &mut Vec<Value>) -> VecDeque<&mut Value> {
    values.iter_mut().rev().collect()
}

fn keyed<Value>(values: &mut Vec<Value>) -> BTreeMap<usize, &mut Value> {
    values.iter_mut().enumerate().collect()
}

fn each<Value>(values: &mut Vec<Value>) -> std::slice::IterMut<'_, Value> {
    values.iter_mut()
}

fn skipping<Value>(values: &mut Vec<Value>) -> impl Iterator<Item = &mut Value> {
    values.iter_mut().skip(1)
}

fn counted<Value>(values: &mut Vec<Value>) -> impl Iterator<Item = (usize, &mut Value)> {
    values.iter_mut().enumerate()
}

fn paired<'a, Value>(
    values: &'a mut Vec<Value>,
    others: &'a mut Vec<Value>,
) -> impl Iterator<Item = (&'a mut Value, &'a mut Value)> {
    values.iter_mut().zip(others.iter_mut())
}

fn chained<'a, Value>(
    values: &'a mut Vec<Value>,
    others: &'a mut Vec<Value>,
) -> impl Iterator<Item = &'a mut Value> {
    values
        .iter_mut()
        .chain(others.iter_mut())
        .step_by(2)
        .take(3)
        .peekable()
        .fuse()
}

fn boxed<'a, Value>(values: &'a mut Vec<Value>) -> Box<dyn Iterator<Item = &'a mut Value> + 'a> {
    Box::new(values.iter_mut())
}

fn stepped<'a, Value: 'a>(
    values: impl Iterator<Item = &'a mut Value>,
    change: impl Fn(&mut Value),
) -> usize {
    let mut count = 0;
    for value in values {
        change(value);
        count += 1;
    }
    count
}

fn lent<Value>(values: &mut Vec<Value>, read: impl Fn(&mut Vec<&mut Value>)) -> usize {
    let mut held: Vec<&mut Value> = values.iter_mut().collect();
    read(&mut held);
    held.len()
}

fn pinned<Value: Unpin>(value: Pin<&mut Value>) -> &mut Value {
    value.get_mut()
}

fn unsized_itself<Value: ?Sized>(value: &mut Value) -> &mut Value {
    value
}

async fn first<Value>(values: &mut [Value]) -> &mut Value {
    &mut values[0]
}

async fn picked<Value>(values: &mut [Value]) -> Option<&mut Value> {
    values.last_mut()
}

fn finished<Output>(future: impl Future<Output = Output>) -> Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
    }
}

fn through<Value>(value: &mut Value, change: fn(&mut Value) -> usize) -> usize {
    change(value) + change(value)
}

fn grown(values: &mut Vec<u8>) -> usize {
    values.push(1);
    values.len()
}

fn fields() {
    let mut first = vec![1_u8];
    let mut second = vec![2_u8];
    let mut third = vec![3_u8];
    {
        let mut held = slot(&mut first, &mut second);
        held.place.push(10);
        *held.place = held.place.iter().map(|value| value + 1).collect();
        held.place = &mut third;
        held.place.push(30);
        if let Some(spare) = &mut held.spare {
            spare.push(20);
        }
        if let Some(spare) = held.spare.as_mut() {
            spare.push(21);
        }
        let Slot { place, spare } = &mut held;
        place.push(31);
        if let Some(spare) = spare {
            **spare = vec![9];
        }
        held.spare = None;
        println!("{} {}", held.place.len(), held.spare.is_none());
    }
    println!("{first:?} {second:?} {third:?}");
    let made = Slot {
        place: &mut first,
        spare: Some(&mut second),
    };
    let Slot {
        place,
        spare: Some(spare),
    } = made
    else {
        return;
    };
    std::mem::swap(place, spare);
    spare.push(5);
    println!("{first:?} {second:?}");
}

fn standard_traits() {
    let mut grid = Grid {
        cells: vec![vec![1_u8], vec![2]],
    };
    grid[0].push(3);
    grid[1] = vec![4, 5];
    let cell = &mut grid[1];
    cell.push(6);
    *cell = cell.iter().rev().copied().collect();
    println!("{:?}", grid.cells);
    let mut guard = Guard {
        held: String::from("a"),
    };
    guard.push('b');
    *guard = format!("{}c", *guard);
    guard.as_mut().push('d');
    guard.deref_mut().push('e');
    println!("{guard:?}");
}

fn traits() {
    let mut guard = Guard { held: vec![1_u8] };
    let mut spare = vec![7_u8];
    kept(&mut guard, &mut spare);
    guard.keep().push(2);
    guard.change(&mut |held| held.push(3));
    println!("{guard:?} {spare:?}");
    let mut keepers: Vec<Box<dyn Keep<Vec<u8>>>> = vec![
        Box::new(Guard { held: vec![1] }),
        Box::new(Guard { held: vec![2] }),
    ];
    for keeper in &mut keepers {
        keeper.keep().push(1);
        keeper.change(&mut |held| held.push(2));
        keeper.take((&mut spare, 1));
        if let Some(held) = keeper.maybe(true) {
            held.push(3);
        }
        let refused = keeper.maybe(false).is_none();
        println!("{:?} {refused} {spare:?}", keeper.keep());
    }
    let mut words = Words {
        words: vec![String::from("one")],
    };
    lent_of(&mut words).push(String::from("two"));
    let mut more = vec![String::from("three")];
    filled(&mut words, &mut more);
    let lender: &mut dyn Lend<Lent = Vec<String>> = &mut words;
    lender.lend().push(String::from("four"));
    lender.fill(&mut vec![String::from("five")]);
    println!("{:?} {more:?}", words.words);
    more.push(String::from("six"));
    traded(&mut words, &mut more);
    println!("{:?} {more:?}", words.words);
    checked_pairs(&mut words, &mut more);
    let refused = words.checked(false).is_none();
    println!("{:?} {more:?} {refused}", words.words);
    let mut texts = vec![String::from("a"), String::from("b")];
    let mut text = String::from("c");
    filled(&mut texts, &mut text);
    lent_of(&mut texts).push('!');
    text.push('d');
    checked_pairs(&mut texts, &mut text);
    println!("{texts:?} {text:?}");
    let mut rows = Rows { seen: 0 };
    let mut row = vec![1_u8, 2];
    shelved(&mut rows, &mut row).push(3);
    rows.row(&mut row).push(4);
    *shelved(&mut rows, &mut row) = vec![row_length(&rows)];
    println!("{} {row:?}", rows.seen);
    let mut left = vec![1_u8];
    let mut right = vec![2_u8];
    let mut held = swapped(&mut left, &mut right, vec![3]);
    left.push(4);
    right.push(5);
    held.push(6);
    println!("{left:?} {right:?} {held:?}");
}

fn values() {
    let mut pair = (vec![1_u8], vec![2_u8]);
    let (left, right) = both(&mut pair);
    left.append(right);
    right.push(8);
    println!("{pair:?}");
    let mut text = String::from("text");
    match tried(&mut text, true) {
        Ok(held) => held.push('!'),
        Err(message) => println!("{message}"),
    }
    println!("{:?}", tried(&mut text, false));
    let taking = taken(Some(&mut text), String::from("new"));
    println!("{taking} {text}");
    println!("{}", taken(None, text));
    let mut bytes = vec![3_u8, 4];
    pinned(Pin::new(&mut bytes)).push(5);
    unsized_itself(&mut bytes[..])[0] = 9;
    unsized_itself(&mut bytes).push(6);
    println!("{bytes:?}");
}

fn collections() {
    let mut rows = vec![vec![1_u8], vec![2], vec![3]];
    for (index, row) in (0_u8..).zip(reversed(&mut rows)) {
        row.push(index);
    }
    for (index, row) in keyed(&mut rows) {
        row.push(if index == 0 { 10 } else { 11 });
    }
    each(&mut rows).for_each(|row| row.push(20));
    for row in skipping(&mut rows) {
        row.push(30);
    }
    for (index, row) in counted(&mut rows) {
        row.push(if index == 1 { 70 } else { 71 });
    }
    let mut others = vec![vec![80_u8], vec![81]];
    for (row, other) in paired(&mut rows, &mut others) {
        std::mem::swap(row, other);
        other.push(82);
    }
    for row in chained(&mut rows, &mut others) {
        row.push(90);
    }
    println!("{others:?}");
    boxed(&mut rows).take(1).for_each(|row| row.push(40));
    println!("{}", stepped(rows.iter_mut(), |row| row.push(50)));
    println!(
        "{}",
        lent(&mut rows, |held| {
            held.swap(0, 2);
            held[0].push(60);
            *held[1] = vec![0];
        })
    );
    println!("{rows:?}");
}

fn futures_and_functions() {
    let mut rows = vec![vec![1_u8], vec![2]];
    finished(async {
        first(&mut rows).await.push(5);
        if let Some(last) = picked(&mut rows).await {
            last.push(6);
            *last = last.iter().rev().copied().collect();
        }
    });
    finished(first(&mut rows)).push(7);
    let of_row: fn(&mut Vec<u8>) -> &mut Vec<u8> = itself::<Vec<u8>>;
    of_row(&mut rows[1]).push(8);
    for row in rows.iter_mut().map(itself::<Vec<u8>>) {
        row.push(9);
    }
    let length = through(&mut rows[0], grown);
    println!("{length} {rows:?}");
    let keep: fn(&mut Guard<Vec<u8>>) -> &mut Vec<u8> = <Guard<Vec<u8>> as Keep<Vec<u8>>>::keep;
    let mut guard = Guard { held: vec![1] };
    keep(&mut guard).push(2);
    println!("{guard:?}");
}

#[derive(Debug, Clone)]
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

#[derive(Debug, Default)]
struct Totals {
    count: usize,
    names: Vec<String>,
}

struct Later(u8);

impl Future for Later {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        if self.0 == 0 {
            return Poll::Ready(());
        }
        self.0 -= 1;
        context.waker().wake_by_ref();
        Poll::Pending
    }
}

fn read() {
    let number = 5;
    let text = String::from("text");
    let held = Noisy("read");
    let mut changed = 1;
    changed += 1;
    let length = finished(async {
        Later(1).await;
        println!("{number} {text} {} {changed}", held.0);
        text.len() + number
    });
    println!("{length} {text} {}", held.0);
}

fn written() {
    let mut number = 1;
    let mut list = vec![1];
    let mut totals = Totals::default();
    let mut array = [0_u8; 3];
    let mut choice = None;
    let mut text = String::from("a");
    let result = finished(async {
        number += 1;
        Later(2).await;
        number *= 10;
        list.push(number);
        totals.count += 1;
        totals.names.push(format!("at {number}"));
        array[1] = 7;
        choice = Some(number);
        text = format!("{text}b");
        Later(1).await;
        text.push('c');
        list = list.iter().map(|value| value * 2).collect();
        number
    });
    println!("{result} {number} {list:?} {totals:?} {array:?} {choice:?} {text}");
}

fn replaced() {
    let mut held = Noisy("first");
    finished(async {
        held = Noisy("second");
        Later(1).await;
        println!("held {}", held.0);
        held = Noisy("third");
    });
    println!("after {}", held.0);
}

fn nested() {
    let mut total = 0;
    let step = 3;
    finished(async {
        let mut inner = 1;
        async {
            inner += step;
            Later(1).await;
            total += inner;
        }
        .await;
        let mut add = |value: i32| total += value;
        add(step);
        add(inner);
        async {
            total *= 2;
        }
        .await;
        println!("{inner} {total}");
    });
    println!("{total}");
}

fn pushed_through(list: &mut Vec<i32>, number: &mut i32, name: &str) -> usize {
    finished(async {
        list.push(*number);
        Later(1).await;
        *number += 1;
        list.push(*number);
        name.len() + list.len()
    })
}

fn parts() {
    let mut totals = Totals {
        count: 1,
        names: vec![String::from("one")],
    };
    let taken = finished(async {
        let names = std::mem::take(&mut totals.names);
        totals.count += names.len();
        Later(1).await;
        names
    });
    println!("{taken:?} {totals:?}");
}

fn unfinished() {
    let mut steps = 0;
    {
        let mut future = pin!(async {
            loop {
                steps += 1;
                Later(1).await;
            }
        });
        let mut context = Context::from_waker(Waker::noop());
        for _ in 0..3 {
            let polled: Poll<()> = future.as_mut().poll(&mut context);
            println!("{}", polled.is_pending());
        }
    }
    println!("{steps}");
}

fn later_given() {
    let number;
    if std::env::args().count() > 100 {
        number = 1;
    } else {
        number = 2;
    }
    println!("{}", finished(async { number + 1 }));
}

fn looped() {
    let mut sum = 0;
    for step in 0..3 {
        finished(async {
            Later(step).await;
            sum += i32::from(step);
        });
    }
    println!("{sum}");
}

fn async_locals() {
    read();
    written();
    replaced();
    nested();
    let mut list = vec![1];
    let mut number = 5;
    let length = pushed_through(&mut list, &mut number, "name");
    println!("{length} {list:?} {number}");
    parts();
    unfinished();
    later_given();
    looped();
}

pub fn main() {
    async_locals();
    fields();
    standard_traits();
    traits();
    values();
    collections();
    futures_and_functions();
}

pub fn panic_case_while_borrowed() {
    let mut steps = vec![Noisy("kept")];
    finished(async {
        steps.push(Noisy("pushed"));
        Later(1).await;
        let limit = steps.len();
        assert!(limit > 2, "only {limit}");
    });
}
