//! Trait objects of traits with an associated type, and of traits with a method generic of its
//! own, which Rust leaves out of the vtable.

pub trait Source {
    type Item;

    fn get(&self) -> Self::Item;

    fn count(&self) -> usize {
        1
    }
}

struct One;

impl Source for One {
    type Item = u8;

    fn get(&self) -> u8 {
        1
    }
}

struct Words(Vec<String>);

impl Source for Words {
    type Item = String;

    fn get(&self) -> String {
        self.0.join(" ")
    }

    fn count(&self) -> usize {
        self.0.len()
    }
}

pub trait Shape {
    fn area(&self) -> u32;

    fn scaled<T: Into<u32>>(&self, by: T) -> u32
    where
        Self: Sized,
    {
        self.area() * by.into()
    }

    fn name(&self) -> String {
        String::from("shape")
    }
}

struct Square(u32);

impl Shape for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}

struct Circle(u32);

impl Shape for Circle {
    fn area(&self) -> u32 {
        3 * self.0 * self.0
    }

    fn name(&self) -> String {
        String::from("circle")
    }
}

fn total(sources: &[Box<dyn Source<Item = u8>>]) -> u32 {
    sources.iter().map(|source| u32::from(source.get())).sum()
}

pub fn main() {
    let one: &dyn Source<Item = u8> = &One;
    println!("{} {}", one.get(), one.count());
    let words: Box<dyn Source<Item = String>> =
        Box::new(Words(vec![String::from("a"), String::from("b")]));
    println!("{} {}", words.get(), words.count());
    println!("{}", total(&[Box::new(One), Box::new(One)]));

    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square(2)), Box::new(Circle(1))];
    for shape in &shapes {
        println!("{} {}", shape.name(), shape.area());
    }
    println!("{}", Square(3).scaled(2u8));
}
