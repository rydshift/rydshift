//! Covers: fixtures::drop_generation, fixtures::drop_glue_bounded.
//! Where drop glue is generated: a constant and an inline `const` used as values, the temporary
//! of a block, an `if`, a `match`, a destructured or refutable `let`, a guard, a `?`, a standard
//! store (`Cell::set`, `clone_from`, `get_or_insert`, a map's repeated key, `repeat`), a thread
//! local, a generic store, a method whose bound implies another; and destructors of types whose
//! parameters have bounds the destructor uses, in another order than the type names them.

use std::cell::Cell;
use std::cmp::Reverse;
use std::collections::HashMap;
use std::fmt::{Debug, Display};
use std::hash::{Hash, Hasher};
use std::ops::Range;

use crate::kit::{Loud, Tick, made};

const CONSTANT: Loud = Loud("constant");

struct Key(&'static str);

impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl Eq for Key {}

impl Hash for Key {
    fn hash<State: Hasher>(&self, state: &mut State) {
        self.0.hash(state);
    }
}

impl Drop for Key {
    fn drop(&mut self) {
        println!("drop key {}", self.0);
    }
}

thread_local! {
    static LOCAL: Cell<Option<Loud>> = const { Cell::new(None) };
}

fn take(value: Loud, borrowed: &Loud) {
    println!("take {} {}", value.0, borrowed.0);
}

fn panicking_index() -> usize {
    println!("index");
    panic!("index")
}

fn replace_generic<Value>(place: &mut Value, value: Value) {
    *place = value;
}

fn temporary_forms(flag: bool) {
    let _block = &{ made("block temporary") };
    let _if_value = &if flag {
        made("if temporary")
    } else {
        made("else temporary")
    };
    let _matched = &match flag {
        true => made("match true temporary"),
        false => made("match false temporary"),
    };
    let Loud(ref destructured) = made("destructured temporary");
    let Some(ref refutable) = Some(made("refutable temporary")) else {
        return;
    };
    println!("bound {destructured} {}", refutable.0);
    println!(
        "field {}",
        (if flag {
            made("field if")
        } else {
            made("field else")
        })
        .0
    );
    println!(
        "array {} boxed {}",
        [made("array")][0].0,
        Box::new(made("boxed")).0
    );
    match flag {
        true if made("guard temporary").0.len() > 2 => println!("guarded"),
        _ => println!("unguarded"),
    }
}

fn try_temporary() -> Option<()> {
    let name = Some(made("try temporary")).as_ref()?.0;
    println!("try {name}");
    Some(())
}

trait ParentBound {
    fn parent(&self) -> &'static str;
}

trait ChildBound: ParentBound {
    fn child(&self) -> &'static str;
}

trait RedundantBound {
    fn choose<T: ChildBound>(&self, value: T) -> &'static str;
}

struct Chooser;

impl RedundantBound for Chooser {
    fn choose<T: ChildBound + ParentBound>(&self, value: T) -> &'static str {
        if value.child().is_empty() {
            value.parent()
        } else {
            value.child()
        }
    }
}

impl ParentBound for Loud {
    fn parent(&self) -> &'static str {
        "parent"
    }
}

impl ChildBound for Loud {
    fn child(&self) -> &'static str {
        self.0
    }
}

fn stores() {
    let cell = Cell::new(made("cell old"));
    cell.set(made("cell new"));
    let mut target = made("clone target");
    target.clone_from(&made("clone source"));
    let mut option = Some(made("option old"));
    option.get_or_insert(made("option unused"));
    let map = HashMap::from([
        (Key("same"), made("map old")),
        (Key("same"), made("map new")),
    ]);
    println!("stores {} {}", target.0, map.len());
    let mut repeated = std::iter::repeat(made("repeat"));
    println!("repeated {:?}", repeated.next().map(|value| value.0));
    drop(repeated);
    LOCAL.set(Some(made("thread local")));
    let mut generic = made("generic old");
    replace_generic(&mut generic, made("generic new"));
    println!(
        "generic {} chosen {}",
        generic.0,
        Chooser.choose(made("chosen"))
    );
}

/// Prints its value, through `Display`, when it is dropped.
struct Guard<T: Display>(T);

impl<T: Display> Drop for Guard<T> {
    fn drop(&mut self) {
        println!("guard {}", self.0);
    }
}

trait Describe {
    fn describe(&self) -> String;
}

impl Describe for u8 {
    fn describe(&self) -> String {
        format!("byte {self}")
    }
}

struct Pair<A: Display, B: Debug + Describe> {
    first: A,
    second: B,
}

impl<B: Debug + Describe, A: Display> Drop for Pair<A, B> {
    fn drop(&mut self) {
        println!(
            "pair {} {:?} ({})",
            self.first,
            self.second,
            self.second.describe()
        );
    }
}

enum Slot<T: Debug> {
    Empty,
    Full(T),
}

impl<T: Debug> Drop for Slot<T> {
    fn drop(&mut self) {
        match self {
            Slot::Empty => println!("slot empty"),
            Slot::Full(value) => println!("slot {value:?}"),
        }
    }
}

struct Holder<T: Display> {
    fixed: Guard<i32>,
    own: Guard<T>,
}

fn generic_holder<T: Display>(value: T) -> Holder<T> {
    let _guard = Guard('x');
    let holder = Holder {
        fixed: Guard(7),
        own: Guard(value),
    };
    println!("holding {} and {}", holder.fixed.0, holder.own.0);
    holder
}

fn bounded() {
    {
        let _first = Guard("first");
        let _second = Guard(2.5);
    }
    let guards: Vec<Guard<u32>> = (1..4).map(Guard).collect();
    drop(guards);
    drop(generic_holder(String::from("own")));
    let _pair = Pair {
        first: "one",
        second: 2u8,
    };
    {
        let _full = Slot::Full(vec![1, 2]);
        let _empty: Slot<u8> = Slot::Empty;
    }
    let inner = Reverse(Tick(1)).0;
    let Reverse(destructured) = Reverse(Tick(2));
    let start = Range {
        start: Tick(3),
        end: Tick(4),
    }
    .start;
    println!("moved out {} {} {}", inner.0, destructured.0, start.0);
}

pub fn main() {
    println!(
        "constant {} inline {}",
        CONSTANT.0,
        (const { Loud("inline") }).0
    );
    temporary_forms(true);
    println!("tried {:?}", try_temporary());
    let pinned = std::pin::pin!(made("pinned"));
    println!("pinned {}", pinned.0);
    made("statement");
    stores();
    bounded();
    println!("end of main");
}

pub fn panic_case_later_temporary() {
    let local = made("local");
    take(made("first"), &[made("later")][panicking_index()]);
    println!("unreachable {}", local.0);
}

pub fn panic_case_borrowed_temporary() {
    let Loud(ref borrowed) = made("borrowed temporary");
    println!("borrowed {borrowed}");
    panic!("after borrow")
}

pub fn panic_case_scope_end() {
    let pinned = std::pin::pin!(made("scope value"));
    println!("scope {}", pinned.0);
    panic!("inside scope")
}

pub fn panic_case_standard_store() {
    let cell = Cell::new(made("standard old"));
    cell.set(made("standard new"));
    panic!("after standard drop")
}

pub fn panic_case_generic_store() {
    let mut generic = made("old");
    replace_generic(&mut generic, {
        let value = made("new");
        println!("new made");
        value
    });
    panic!("after replace")
}

pub fn panic_case_implied_bounds() {
    println!("bound chose {}", Chooser.choose(made("bound value")));
    panic!("after bound")
}
