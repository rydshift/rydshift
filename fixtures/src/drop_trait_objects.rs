//! A boxed trait object drops the value it owns, whatever its concrete type is; a trait object
//! made from a reference drops nothing.

trait Shape {
    fn area(&self) -> u32;
    fn name(&self) -> &'static str;
}

struct Square(u32);
struct Noisy(&'static str, u32);

impl Shape for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }
    fn name(&self) -> &'static str {
        "square"
    }
}

impl Shape for Noisy {
    fn area(&self) -> u32 {
        self.1
    }
    fn name(&self) -> &'static str {
        self.0
    }
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn boxed(noisy: bool, name: &'static str) -> Box<dyn Shape> {
    if noisy {
        Box::new(Noisy(name, 3))
    } else {
        Box::new(Square(4))
    }
}

fn describe(shape: &dyn Shape) -> u32 {
    println!("{} has area {}", shape.name(), shape.area());
    shape.area()
}

fn consume(shape: Box<dyn Shape>) -> u32 {
    println!("consuming {}", shape.name());
    shape.area()
}

pub fn main() {
    let first = boxed(true, "first");
    let second = boxed(false, "second");
    println!("{}", describe(first.as_ref()) + describe(second.as_ref()));
    let borrowed = Noisy("borrowed", 5);
    println!("{}", describe(&borrowed));
    println!("{}", consume(boxed(true, "consumed")));
    let shapes = [boxed(true, "in array"), boxed(false, "plain")];
    println!("{}", shapes.len());
    let mut slot = boxed(true, "old");
    println!("slot {}", slot.name());
    slot = boxed(true, "new");
    println!("slot {}", slot.name());
    println!("end");
}
