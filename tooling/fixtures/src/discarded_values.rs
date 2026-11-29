use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn make(name: &'static str) -> Noisy {
    Noisy(name)
}

struct Node {
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

pub fn main() {
    let mut items = vec![Noisy("a"), Noisy("b"), Noisy("c")];
    items.remove(0);
    println!("after remove");
    items.pop();
    println!("after pop");
    make("discarded");
    println!("after call");
    let _ = make("underscore");
    println!("after underscore");
    let _kept = make("kept");
    println!("after kept");
    items.swap_remove(0);
    println!("after swap_remove {}", items.len());

    let root = Rc::new(Node {
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    });
    let child = Rc::new(Node {
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    });
    let leaf = Rc::new(Node {
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    });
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
    let _ = std::mem::replace(&mut items, vec![Noisy("fresh")]);
    println!("replaced");
    println!("end");
}
