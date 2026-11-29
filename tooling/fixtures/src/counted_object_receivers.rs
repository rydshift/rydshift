//! A trait object's method that takes `self: Rc<Self>` or `self: Arc<Self>`: called through an
//! `Rc` of the object, which the call consumes, while another `Rc` of the same value counts.

use std::rc::Rc;
use std::sync::Arc;

trait Shape {
    fn area(&self) -> u32;
    fn consume(self: Rc<Self>) -> u32;
    fn shared(self: Arc<Self>) -> String;
}

struct Square {
    side: u32,
}

impl Drop for Square {
    fn drop(&mut self) {
        println!("drop square {}", self.side);
    }
}

impl Shape for Square {
    fn area(&self) -> u32 {
        self.side * self.side
    }
    fn consume(self: Rc<Self>) -> u32 {
        println!("strong {}", Rc::strong_count(&self));
        self.side
    }
    fn shared(self: Arc<Self>) -> String {
        format!("arc {} {}", self.side, Arc::strong_count(&self))
    }
}

fn through<T: Shape + ?Sized>(shape: Rc<T>) -> u32 {
    shape.consume() + 100
}

pub fn main() {
    let shape: Rc<dyn Shape> = Rc::new(Square { side: 3 });
    let other = Rc::clone(&shape);
    println!("{}", shape.area());
    println!("{}", shape.consume());
    println!("left {}", Rc::strong_count(&other));
    println!("{}", other.consume());
    let arc: Arc<dyn Shape> = Arc::new(Square { side: 4 });
    println!("{}", arc.shared());
    let generic: Rc<dyn Shape> = Rc::new(Square { side: 5 });
    println!("{}", through(generic));
    println!("end");
}
