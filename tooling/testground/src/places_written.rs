//! Covers: fixtures::indexed_assignment, fixtures::inout_places, fixtures::mutable_reference_records,
//! fixtures::mutable_reference_views.
//! Places written through: an index, a field, an element and a mutable reference handed in and
//! out of functions, through operator records and views of what a reference lends.

use std::borrow::BorrowMut;
use std::collections::{BTreeMap, HashMap};
use std::hint::black_box;

fn store_in_slice(values: &mut [i32], index: usize, value: i32) {
    values[index] = value;
}

fn indexed() {
    let mut values = vec![1, 2, 3];
    values[black_box(0)] = 10;
    values[black_box(2)] = 30;
    values[black_box(1)] += 5;
    println!("vec = {values:?} {}", values.len());

    let mut fixed = [0; 4];
    fixed[black_box(3)] = 7;
    fixed[black_box(0)] -= 2;
    println!("array = {fixed:?}");

    store_in_slice(&mut fixed[1..3], 1, 9);
    store_in_slice(&mut values, 0, 11);
    println!("slice = {fixed:?} {values:?}");

    let mut grid = vec![vec![0u8; 2]; 2];
    grid[black_box(1)][black_box(0)] = 4;
    grid[black_box(0)][black_box(1)] += 2;
    println!("grid = {grid:?}");

    let mut names = vec![String::from("ann"), String::from("bob")];
    names[black_box(1)] = String::from("cy");
    names[black_box(0)].push('e');
    println!("names = {names:?}");
}

pub fn panic_case_vec_store_past_the_end() {
    let mut values = vec![1, 2, 3];
    values[black_box(3)] = 4;
    println!("unreachable {values:?}");
}

pub fn panic_case_vec_compound_store_past_the_end() {
    let mut values = vec![1, 2, 3];
    values[black_box(7)] += 4;
    println!("unreachable {values:?}");
}

pub fn panic_case_array_store_past_the_end() {
    let mut fixed = [0; 4];
    fixed[black_box(4)] = 1;
    println!("unreachable {fixed:?}");
}

pub fn panic_case_slice_store_past_the_end() {
    let mut fixed = [0; 4];
    store_in_slice(&mut fixed[1..3], 2, 9);
    println!("unreachable {fixed:?}");
}

pub fn panic_case_nested_store_past_the_end() {
    let mut grid = vec![vec![0u8; 2]; 2];
    grid[black_box(1)][black_box(2)] = 4;
    println!("unreachable {grid:?}");
}

pub fn panic_case_empty_vec_store() {
    let mut values: Vec<String> = Vec::new();
    values[black_box(0)] = String::from("first");
    println!("unreachable {values:?}");
}

struct Pair {
    left: i32,
    right: i32,
}

struct Holder {
    pair: Pair,
    values: Vec<i32>,
    boxed: Box<i32>,
}

fn inout_bump(value: &mut i32) {
    *value += 1;
}

fn swap_values(left: &mut i32, right: &mut i32) {
    std::mem::swap(left, right);
}

fn add_then_panic(value: &mut i32, by: i32) {
    *value += by;
    if by > 10 {
        panic!("too much: {by}");
    }
    *value += by;
}

fn count_down(value: &mut i32, steps: u32) {
    if steps == 0 {
        return;
    }
    *value -= 1;
    count_down(&mut *value, steps - 1);
}

fn alias_parameter(value: &mut i32) {
    let alias = &mut *value;
    *alias += 3;
}

fn memory_parameter(value: &mut i32) -> (i32, i32) {
    let replaced = std::mem::replace(value, 101);
    let taken = std::mem::take(value);
    (replaced, taken)
}

fn first_of<T: Copy>(values: &mut [T]) -> T {
    values[0]
}

fn replace_generic<T>(value: &mut T, replacement: T) -> T {
    std::mem::replace(value, replacement)
}

trait Slot {
    type Value;
}

struct NumberSlot;

impl Slot for NumberSlot {
    type Value = i32;
}

fn replace_projected<S: Slot>(_: &S, value: &mut S::Value, replacement: S::Value) -> S::Value {
    std::mem::replace(value, replacement)
}

trait MutableNumber {
    fn add(&mut self, by: i32);
    fn get(&self) -> i32;
}

struct Number(i32);

impl MutableNumber for Number {
    fn add(&mut self, by: i32) {
        self.0 += by;
    }

    fn get(&self) -> i32 {
        self.0
    }
}

fn change_object(value: &mut dyn MutableNumber) {
    value.add(4);
}

fn change_slice(values: &mut [i32]) {
    values[0] += 5;
}

fn call_closure(callback: &mut dyn FnMut(i32) -> i32) -> i32 {
    callback(6)
}

fn plus_one(value: i32) -> i32 {
    value + 1
}

fn plus_two(value: i32) -> i32 {
    value + 2
}

fn change_function(function: &mut fn(i32) -> i32) {
    *function = plus_two;
}

fn change_runtime_objects(values: &mut Vec<i32>, text: &mut String, map: &mut HashMap<i32, i32>) {
    values.push(8);
    text.push('!');
    map.insert(9, 10);
}

fn kept(value: &mut i32) -> &mut i32 {
    *value += 100;
    value
}

trait Adjust {
    fn adjust(&self, value: &mut i32);

    fn adjust_twice(&self, value: &mut i32) {
        self.adjust(value);
        self.adjust(value);
    }
}

struct Doubling;

impl Adjust for Doubling {
    fn adjust(&self, value: &mut i32) {
        *value *= 2;
    }
}

fn adjust_through<A: Adjust>(adjusting: &A, value: &mut i32) {
    adjusting.adjust_twice(value);
}

struct Counted {
    name: &'static str,
    drops: i32,
}

impl Drop for Counted {
    fn drop(&mut self) {
        self.drops += 1;
        println!("drop {} after {} changes", self.name, self.drops);
    }
}

fn inout() {
    let mut holder = Holder {
        pair: Pair { left: 1, right: 2 },
        values: vec![10, 20, 30],
        boxed: Box::new(5),
    };
    inout_bump(&mut holder.pair.left);
    inout_bump(&mut holder.values[1]);
    inout_bump(&mut holder.boxed);
    println!(
        "bumped {} {} {}",
        holder.pair.left, holder.values[1], holder.boxed
    );

    swap_values(&mut holder.pair.left, &mut holder.pair.right);
    println!("swapped {} {}", holder.pair.left, holder.pair.right);

    let mut captured = Pair { left: 7, right: 8 };
    let mut swap_captured = || swap_values(&mut captured.left, &mut captured.right);
    swap_captured();
    swap_captured();
    swap_captured();
    println!("captured {} {}", captured.left, captured.right);

    let mut counter = 10;
    count_down(&mut counter, 4);
    println!("counted down to {counter}");

    let field_alias = &mut holder.pair.left;
    *field_alias += 10;
    let element_alias = &mut holder.values[2];
    *element_alias += 20;
    let box_alias = &mut *holder.boxed;
    *box_alias += 30;
    alias_parameter(&mut counter);
    println!(
        "aliases {} {} {} {}",
        holder.pair.left, holder.values[2], holder.boxed, counter
    );

    let mut retained = 40;
    let retained_alias = &mut retained;
    *retained_alias += 1;
    let stored = retained_alias;
    *stored += 1;
    println!("retained {retained}");

    std::mem::swap(&mut holder.pair.left, &mut holder.pair.right);
    let old_element = std::mem::replace(&mut holder.values[0], 77);
    let taken_box = std::mem::take(&mut *holder.boxed);
    let mut place_parameter = 90;
    let old_parameter = std::mem::replace(&mut place_parameter, 91);
    let parameter_results = memory_parameter(&mut place_parameter);
    println!(
        "memory {} {} {} {} {} {}",
        holder.pair.left,
        holder.pair.right,
        old_element,
        holder.values[0],
        taken_box,
        old_parameter + place_parameter + parameter_results.0 + parameter_results.1
    );

    println!("first {}", first_of(&mut holder.values));

    let mut generic = 11;
    let old_generic = replace_generic(&mut generic, 12);
    let mut projected = 13;
    let old_projected = replace_projected(&NumberSlot, &mut projected, 14);
    println!("generic {old_generic} {generic} projected {old_projected} {projected}");

    let mut number = Number(15);
    change_object(&mut number);
    println!("object {}", number.get());

    let mut sliced = [16, 17];
    change_slice(&mut sliced);
    println!("slice {} {}", sliced[0], sliced[1]);

    let mut closure_total = 18;
    let mut closure = |by| {
        closure_total += by;
        closure_total
    };
    let closure_result = call_closure(&mut closure);
    println!("closure {closure_result} {closure_total}");

    let mut function: fn(i32) -> i32 = plus_one;
    change_function(&mut function);
    println!("function {}", function(20));

    let mut runtime_values = vec![21];
    let mut runtime_text = String::from("runtime");
    let mut runtime_map = HashMap::new();
    change_runtime_objects(&mut runtime_values, &mut runtime_text, &mut runtime_map);
    println!(
        "runtime {} {} {}",
        runtime_values[1], runtime_text, runtime_map[&9]
    );

    let mut held = 1;
    let through = kept(&mut held);
    *through += 1;
    println!("kept {held}");

    let mut adjusted = 3;
    Doubling.adjust(&mut adjusted);
    Doubling.adjust_twice(&mut adjusted);
    adjust_through(&Doubling, &mut adjusted);
    let object: &dyn Adjust = &Doubling;
    object.adjust(&mut adjusted);
    println!("adjusted {adjusted}");

    let mut written = 1;
    add_then_panic(&mut written, 2);
    println!("after no panic {written}");

    let counted = Counted {
        name: "counted",
        drops: 0,
    };
    drop(counted);
}

pub fn panic_case_write_then_panic() {
    let mut value = Counted {
        name: "partly written",
        drops: 0,
    };
    add_then_panic(&mut value.drops, 50);
}

fn records_bump(value: &mut i32) -> &mut i32 {
    *value += 1;
    value
}

fn records() {
    let mut number = 4;
    let reference = &mut number;
    println!("{} {:?}", reference, reference);
    println!("{}", records_bump(&mut number));
    let mut ordered: BTreeMap<&str, i32> = BTreeMap::new();
    println!("{}", ordered.entry("b").or_insert(7));
    let mut text = String::from("a");
    let borrowed = &mut text;
    borrowed.push('b');
    println!("{borrowed} {}", borrowed.len());
}

fn views() {
    let mut values = vec![1, 2, 3];
    let mut lent = &mut values;
    let slice: &mut [i32] = AsMut::<[i32]>::as_mut(&mut lent);
    slice[0] = 9;
    println!("{values:?}");
    let mut number = 5;
    let mut held = &mut number;
    let borrowed: &mut i32 = BorrowMut::<i32>::borrow_mut(&mut held);
    *borrowed += 1;
    println!("{number}");
    let mut text = String::from("ab");
    let mut lent_text = &mut text;
    let view: &mut str = <&mut String as AsMut<str>>::as_mut(&mut lent_text);
    println!("{view} {}", view.len());
    println!("{text}");
}

pub fn main() {
    indexed();
    inout();
    records();
    views();
}
