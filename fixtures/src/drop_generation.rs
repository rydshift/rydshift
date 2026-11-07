use std::cell::Cell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

#[derive(Clone)]
struct Noisy(&'static str);

const CONSTANT: Noisy = Noisy("constant");

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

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
    static LOCAL: Cell<Option<Noisy>> = const { Cell::new(None) };
}

fn make(name: &'static str) -> Noisy {
    println!("make {name}");
    Noisy(name)
}

fn take(value: Noisy, borrowed: &Noisy) {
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
    let _block = &{ make("block temporary") };
    let _if_value = &if flag {
        make("if temporary")
    } else {
        make("else temporary")
    };
    let _matched = &match flag {
        true => make("match true temporary"),
        false => make("match false temporary"),
    };
    let Noisy(ref destructured) = make("destructured temporary");
    println!("destructured {destructured}");
    let Some(ref refutable) = Some(make("refutable temporary")) else {
        return;
    };
    println!("refutable {}", refutable.0);
    println!(
        "field {}",
        (if flag {
            make("field if")
        } else {
            make("field else")
        })
        .0
    );
    println!("array {}", [make("array")][0].0);
    println!("boxed {}", Box::new(make("boxed")).0);
}

fn super_let_first() {
    let pinned = std::pin::pin!(make("pinned"));
    println!("pinned {}", pinned.0);
}

fn match_guard(flag: bool) {
    match flag {
        true if make("guard temporary").0.len() > 2 => println!("guarded"),
        _ => println!("unguarded"),
    }
}

fn try_temporary() -> Option<()> {
    let name = Some(make("try temporary")).as_ref()?.0;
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

impl ParentBound for Noisy {
    fn parent(&self) -> &'static str {
        "parent"
    }
}

impl ChildBound for Noisy {
    fn child(&self) -> &'static str {
        self.0
    }
}

pub fn main() {
    println!("constant {}", CONSTANT.0);
    println!("inline {}", (const { Noisy("inline") }).0);
    temporary_forms(true);
    super_let_first();
    match_guard(true);
    println!("tried {}", try_temporary().is_some());
    make("statement");
    println!("after statement");

    let cell = Cell::new(make("cell old"));
    cell.set(make("cell new"));
    println!("after cell set");

    let mut target = make("clone target");
    let source = make("clone source");
    target.clone_from(&source);
    println!("after clone from {}", target.0);

    let mut option = Some(make("option old"));
    option.get_or_insert(make("option unused"));
    println!("after get or insert");

    let map = HashMap::from([
        (Key("same"), make("map old")),
        (Key("same"), make("map new")),
    ]);
    println!("map length {}", map.len());

    let mut repeated = std::iter::repeat(make("repeat"));
    let Some(repeated_value) = repeated.next() else {
        return;
    };
    println!("repeated {}", repeated_value.0);
    drop(repeated);

    LOCAL.set(Some(make("thread local")));
    println!("after local set");

    let mut generic = make("generic old");
    replace_generic(&mut generic, make("generic new"));
    println!("after generic {}", generic.0);

    let chosen = Chooser.choose(make("chosen"));
    println!("chosen {chosen}");
}

pub fn panic_case_later_temporary() {
    let local = make("local");
    take(make("first"), &[make("later")][panicking_index()]);
    println!("unreachable {}", local.0);
}

pub fn panic_case_temporary() {
    let Noisy(ref borrowed) = make("borrowed temporary");
    println!("borrowed {borrowed}");
    panic!("after borrow")
}

pub fn panic_case_scope_end() {
    let pinned = std::pin::pin!(make("scope value"));
    println!("scope {}", pinned.0);
    panic!("inside scope")
}

pub fn panic_case_standard_drop() {
    let cell = Cell::new(make("standard old"));
    cell.set(make("standard new"));
    panic!("after standard drop")
}

pub fn panic_case_generic_store() {
    let mut generic = make("old");
    replace_generic(&mut generic, {
        let made = make("new");
        println!("new made");
        made
    });
    panic!("after replace")
}

pub fn panic_case_implied_bounds() {
    let chosen = Chooser.choose(make("bound value"));
    println!("bound chose {chosen}");
    panic!("after bound")
}
