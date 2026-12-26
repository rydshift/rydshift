//! Covers: fixtures::borrowed_chains.
//! Types that hold a reference to a value of their own type: a scope within another, as an
//! interpreter's are, a list of borrowed links, an enum whose case borrows one of itself, two types
//! that borrow each other, one that borrows itself inside a tuple and another struct, and one
//! that borrows itself at another argument, each depth another instantiation.

/// A scope that names one value, within another.
#[derive(Clone, Copy, Debug)]
struct Scope<'outer> {
    name: &'static str,
    value: i32,
    outer: Option<&'outer Scope<'outer>>,
}

impl Scope<'_> {
    fn found(&self, name: &str) -> Option<i32> {
        if self.name == name {
            return Some(self.value);
        }
        self.outer.and_then(|outer| outer.found(name))
    }

    fn depth(&self) -> usize {
        self.outer.map_or(0, Scope::depth) + 1
    }
}

/// An expression whose operands are borrowed.
enum Term<'operand> {
    Number(i32),
    Sum(&'operand Term<'operand>, &'operand Term<'operand>),
    Negated { term: &'operand Term<'operand> },
}

fn evaluated(term: &Term<'_>) -> i32 {
    match term {
        Term::Number(number) => *number,
        Term::Sum(left, right) => evaluated(left) + evaluated(right),
        Term::Negated { term } => -evaluated(term),
    }
}

struct Parent<'family> {
    name: &'static str,
    child: Option<&'family Child<'family>>,
}

struct Child<'family> {
    name: &'static str,
    parent: Option<&'family Parent<'family>>,
}

struct Weighed<Held> {
    held: Held,
    weight: u32,
}

/// A step that borrows the one before it beside how long it took, inside another struct.
struct Step<'before, Held> {
    held: Held,
    before: Weighed<Option<(&'before Step<'before, Held>, u32)>>,
}

fn total<Held>(step: &Step<'_, Held>) -> u32 {
    let earlier = match &step.before.held {
        Some((before, took)) => total(before) + took,
        None => 0,
    };
    earlier + step.before.weight
}

/// A value, or one of an option of it: each depth is another instantiation.
enum Nest<'held, Held> {
    Flat(Held),
    Deeper(&'held Nest<'held, Option<Held>>),
}

struct Layered<'held, Held> {
    held: Held,
    deeper: Option<&'held Layered<'held, Option<Held>>>,
}

pub fn main() {
    let global = Scope {
        name: "global",
        value: 1,
        outer: None,
    };
    let function = Scope {
        name: "function",
        value: 2,
        outer: Some(&global),
    };
    let mut block = Scope {
        name: "block",
        value: 3,
        outer: Some(&function),
    };
    println!(
        "{:?} {:?} {:?} {}",
        block.found("block"),
        block.found("global"),
        block.found("none"),
        block.depth()
    );
    let copied = block;
    block.outer = None;
    block.value = 4;
    println!("{} {} {}", copied.depth(), block.depth(), copied.value);
    println!("{function:?}");
    let (two, three) = (Term::Number(2), Term::Number(3));
    let sum = Term::Sum(&two, &three);
    let negated = Term::Negated { term: &sum };
    println!("{}", evaluated(&Term::Sum(&negated, &two)));
    let lone = Parent {
        name: "lone",
        child: None,
    };
    let child = Child {
        name: "child",
        parent: Some(&lone),
    };
    let parent = Parent {
        name: "parent",
        child: Some(&child),
    };
    println!(
        "{} {:?} {:?}",
        parent.name,
        parent.child.map(|child| child.name),
        parent
            .child
            .and_then(|child| child.parent)
            .map(|parent| (parent.name, parent.child.is_none()))
    );
    let first = Step {
        held: String::from("first"),
        before: Weighed {
            held: None,
            weight: 5,
        },
    };
    let second = Step {
        held: String::from("second"),
        before: Weighed {
            held: Some((&first, 7)),
            weight: 11,
        },
    };
    println!("{} {} {}", first.held, second.held, total(&second));
    let innermost = Nest::Flat(Some(Some(9)));
    let within = Nest::Deeper(&innermost);
    let nest: Nest<'_, i32> = Nest::Deeper(&within);
    if let Nest::Deeper(Nest::Deeper(Nest::Flat(held))) = nest {
        println!("{held:?}");
    }
    let under = Layered {
        held: Some('u'),
        deeper: None,
    };
    let over = Layered {
        held: 'o',
        deeper: Some(&under),
    };
    println!(
        "{} {:?}",
        over.held,
        over.deeper
            .map(|deeper| (deeper.held, deeper.deeper.is_none()))
    );
}
