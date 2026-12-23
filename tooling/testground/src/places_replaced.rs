//! Covers: fixtures_addresses::replaced_places.
//! Raw pointers to places a function gives new values whole while the pointers live: a variable,
//! a part of one whose holder is assigned, an element, through a closure and in a loop. The
//! pointer reads what the place holds now, and what moved out of the place stays what it was.

struct Node {
    value: u32,
    inner: Inner,
}

struct Inner {
    names: Vec<String>,
    count: u32,
}

impl Node {
    fn new(value: u32, name: &str) -> Node {
        Node {
            value,
            inner: Inner {
                names: vec![name.to_owned()],
                count: value + 1,
            },
        }
    }
}

fn shown(label: &str, node: &Node) {
    println!(
        "{label}: {} {:?} {}",
        node.value, node.inner.names, node.inner.count
    );
}

fn variable() {
    let mut node = Node::new(1, "first");
    let at = &raw const node;
    node = Node::new(2, "second");
    // SAFETY: `at` points at `node`, which is alive.
    unsafe { shown("assigned", &*at) };
    let moved = node;
    node = Node::new(3, "third");
    shown("moved", &moved);
    // SAFETY: as above.
    unsafe { shown("assigned again", &*at) };
    println!("same place {}", std::ptr::eq(at, &raw const node));
}

fn part() {
    let mut pair = (1, 2);
    let first = &raw const pair.0;
    pair = (3, 4);
    // SAFETY: `first` points at a field of `pair`, which is alive.
    println!("part {} {}", unsafe { *first }, pair.1);

    let mut node = Node::new(1, "outer");
    let names = &raw const node.inner.names;
    let count = &raw mut node.inner.count;
    node = Node::new(5, "replaced");
    // SAFETY: both point at parts of `node`, which is alive.
    unsafe {
        println!("parts {:?} {}", *names, *count);
        *count += 10;
    }
    shown("written", &node);
    let Node { inner, .. } = node;
    node = Node::new(7, "after");
    println!("taken {:?} {}", inner.names, inner.count);
    // SAFETY: as above.
    println!("again {:?} {}", unsafe { &*names }, unsafe { *count });
    node.inner = Inner {
        names: vec!["inner".to_owned()],
        count: 0,
    };
    // SAFETY: as above.
    println!("inner {:?} {}", unsafe { &*names }, unsafe { *count });
    shown("whole", &node);
}

fn element() {
    let mut nodes = [Node::new(1, "a"), Node::new(2, "b")];
    let second = &raw const nodes[1];
    nodes[1] = Node::new(3, "c");
    // SAFETY: `second` points at an element of `nodes`, which is alive.
    unsafe { shown("element", &*second) };
    nodes = [Node::new(4, "d"), Node::new(5, "e")];
    // SAFETY: as above.
    unsafe { shown("array", &*second) };
    let [first, last] = nodes;
    nodes = [Node::new(6, "f"), Node::new(7, "g")];
    shown("first", &first);
    shown("last", &last);
    // SAFETY: as above.
    unsafe { shown("element again", &*second) };
    println!("{}", nodes.len());
}

fn closure() {
    let mut node = Node::new(1, "before");
    let at = &raw const node;
    let mut replace = |value| node = Node::new(value, "by a closure");
    replace(8);
    replace(9);
    // SAFETY: `at` points at `node`, which is alive.
    unsafe { shown("closure", &*at) };
    let keep = move || shown("kept", &node);
    keep();
}

fn looped() {
    let mut node;
    let mut at: *const Node = std::ptr::null();
    let mut sum = 0;
    let mut kept = Vec::new();
    for turn in 0..3 {
        node = Node::new(turn, "turn");
        if at.is_null() {
            at = &raw const node;
        }
        // SAFETY: `at` points at `node`, which holds a value here.
        sum += unsafe { (*at).value } * 10 + node.value;
        kept.push(node);
    }
    println!("looped {sum}");
    for node in &kept {
        shown("pushed", node);
    }
}

fn vectors() {
    let mut items = vec![1];
    let at = &raw const items;
    items = vec![2, 3];
    // SAFETY: `at` points at `items`, which is alive.
    println!("{} {}", unsafe { (*at).len() }, items.len());
    let taken = std::mem::take(&mut items);
    println!("{} {}", taken.capacity(), items.capacity());

    let mut text = String::from("one");
    let shown = &raw const text;
    text = String::from("two");
    // SAFETY: `shown` points at `text`, which is alive.
    println!("{} {text}", unsafe { &*shown });

    let mut number = 1;
    let number_at = &raw mut number;
    number = 2;
    // SAFETY: `number_at` points at `number`, which is alive.
    unsafe { *number_at += 5 };
    println!("{number}");
}

struct Loud {
    name: &'static str,
    held: Held,
}

struct Held(&'static str);

impl Drop for Held {
    fn drop(&mut self) {
        println!("{} drops", self.0);
    }
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("{} drops, holding {}", self.name, self.held.0);
    }
}

fn loud(name: &'static str, held: &'static str) -> Loud {
    Loud {
        name,
        held: Held(held),
    }
}

fn dropped(take: bool) {
    let mut value = loud("first", "one");
    let at = &raw const value;
    value = loud("second", "two");
    // SAFETY: `at` points at `value`, which is alive.
    println!("now {}", unsafe { (*at).name });
    let taken = if take { Some(value) } else { None };
    value = loud("third", "three");
    println!("assigned");
    // SAFETY: as above.
    println!("now {}", unsafe { (*at).name });
    if let Some(taken) = &taken {
        println!("taken {}", taken.name);
    }
    println!("end {}", value.name);

    let mut parts = (Held("left"), Held("right"));
    let left = &raw const parts.0;
    drop(parts.0);
    parts.0 = Held("new left");
    // SAFETY: `left` points at a part of `parts`, which is alive.
    println!("{}", unsafe { (*left).0 });
    parts = (Held("last left"), Held("last right"));
    // SAFETY: as above.
    println!("{} {}", unsafe { (*left).0 }, parts.1.0);
}

pub fn main() {
    variable();
    part();
    element();
    closure();
    looped();
    vectors();
    dropped(true);
    println!("--");
    dropped(false);
}

struct Broken(u32);

impl Drop for Broken {
    fn drop(&mut self) {
        println!("{} drops", self.0);
        assert!(self.0 != 1, "a drop of what is replaced panics");
    }
}

pub fn panic_case_replaced_drop() {
    let mut value = Broken(1);
    let at = &raw const value;
    value = Broken(2);
    // SAFETY: `at` points at `value`, which is alive.
    println!("unreached {} {}", unsafe { (*at).0 }, value.0);
}
