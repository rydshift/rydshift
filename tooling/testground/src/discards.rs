//! Covers: fixtures::discarded_values, fixtures::discarded_parts.
//! Values thrown away: a removed element, a call's result, `let _`, what a combinator of
//! `Option`, `Result` or `bool` does not keep, and a shared tree whose links are counted. Each
//! panic case drops what it discards with a drop that panics.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use crate::kit::{Brittle, Loud, made};

struct Node {
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

fn node() -> Rc<Node> {
    Rc::new(Node {
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    })
}

fn ok(label: &'static str) -> Result<Loud, Loud> {
    Ok(Loud(label))
}

fn err(label: &'static str) -> Result<Loud, Loud> {
    Err(Loud(label))
}

fn some(label: &'static str) -> Option<Loud> {
    Some(Loud(label))
}

fn none() -> Option<Loud> {
    None
}

fn removed() {
    let mut items = vec![Loud("a"), Loud("b"), Loud("c")];
    items.remove(0);
    println!("after remove");
    items.pop();
    println!("after pop");
    made("discarded");
    let _kept = made("kept");
    items.swap_remove(0);
    println!("after swap_remove {}", items.len());
    let root = node();
    let child = node();
    let leaf = node();
    *child.parent.borrow_mut() = Rc::downgrade(&root);
    *leaf.parent.borrow_mut() = Rc::downgrade(&child);
    root.children.borrow_mut().push(Rc::clone(&child));
    child.children.borrow_mut().push(Rc::clone(&leaf));
    println!(
        "counts {} {}",
        Rc::strong_count(&child),
        Rc::weak_count(&child)
    );
    root.children.borrow_mut().remove(0);
    println!(
        "counts {} {}",
        Rc::strong_count(&child),
        Rc::weak_count(&child)
    );
    drop(child);
    println!("parent alive {}", leaf.parent.borrow().upgrade().is_some());
    let _ = std::mem::replace(&mut items, vec![Loud("fresh")]);
    println!("replaced");
}

fn combinators() {
    println!("ok {} {}", ok("a").ok().is_some(), err("b").ok().is_some());
    println!(
        "err {} {}",
        ok("c").err().is_some(),
        err("d").err().is_some()
    );
    println!(
        "unwrap {} {} {}",
        ok("e").unwrap().0,
        err("f").unwrap_err().0,
        ok("g").expect("ok").0
    );
    println!("unwrap_or {}", ok("h").unwrap_or(Loud("h fallback")).0);
    println!("unwrap_or {}", err("i").unwrap_or(Loud("i fallback")).0);
    println!("or {:?}", some("j").or(some("j other")).map(|kept| kept.0));
    println!("or {:?}", none().or(some("k other")).map(|kept| kept.0));
    println!("unwrap_or {}", some("l").unwrap_or(Loud("l fallback")).0);
    println!("unwrap_or {}", none().unwrap_or(Loud("m fallback")).0);
    println!(
        "ok_or {} {}",
        some("n").ok_or(Loud("n error")).is_ok(),
        none().ok_or(Loud("o")).is_ok()
    );
    let mapped = some("p").map_or(Loud("p fallback"), |inner| {
        println!("mapping {}", inner.0);
        inner
    });
    println!("map_or {}", mapped.0);
    drop(mapped);
    println!(
        "filter {}",
        some("q").filter(|inner| inner.0 == "q").is_some()
    );
    println!(
        "filter {}",
        some("r").filter(|inner| inner.0 == "x").is_some()
    );
    println!(
        "zip {} {}",
        some("s").zip(some("s other")).is_some(),
        some("t").zip(none()).is_some()
    );
    println!(
        "xor {} {}",
        some("u").xor(some("u other")).is_some(),
        none().xor(some("v")).is_some()
    );
    let chosen = true;
    println!("then_some {}", chosen.then_some(Loud("w")).is_some());
    println!("then_some {}", (!chosen).then_some(Loud("x")).is_some());
}

pub fn main() {
    removed();
    combinators();
    println!("end");
}

fn held(value: Brittle) -> Option<Brittle> {
    Some(value)
}

fn empty() -> Option<Brittle> {
    None
}

fn failed(error: Brittle) -> Result<Brittle, Brittle> {
    Err(error)
}

pub fn panic_case_unwrap_or_fallback() {
    let _ = held(Brittle::quiet("held while fallback unwinds"))
        .unwrap_or(Brittle::panicking("unused fallback"));
}

pub fn panic_case_then_some() {
    let _ = false.then_some(Brittle::panicking("then_some value"));
}

pub fn panic_case_filter() {
    let _ = held(Brittle::panicking("filtered payload")).filter(|_| false);
}

pub fn panic_case_zip() {
    let _ = held(Brittle::panicking("unpartnered payload")).zip(empty());
}

pub fn panic_case_xor() {
    let _ = held(Brittle::panicking("xor left")).xor(held(Brittle::quiet("xor right")));
}

pub fn panic_case_map_or_fallback() {
    let _ =
        Some(Brittle::quiet("mapped input")).map_or(Brittle::panicking("map fallback"), |input| {
            println!("mapping {}", input.name);
            drop(input);
            Brittle::quiet("mapped output while fallback unwinds")
        });
}

pub fn panic_case_result_error() {
    let _ = failed(Brittle::panicking("result error"))
        .unwrap_or(Brittle::quiet("fallback while error unwinds"));
}

pub fn panic_case_result_ok() {
    let _ = failed(Brittle::panicking("ok discarded error")).ok();
}

pub fn panic_case_result_err() {
    let _ = Ok::<Brittle, Brittle>(Brittle::panicking("err discarded value")).err();
}
