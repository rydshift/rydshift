//! An owning `dyn Debug` drops the concrete value it erased.

use std::fmt::Debug;
use std::rc::Rc;

struct Wrapped<Value: ?Sized>(Value);

pub fn main() {
    let original = Rc::new(9u32);
    let shown: Box<dyn Debug> = Box::new(original.clone());
    println!("{shown:?}");
    println!("owners {}", Rc::strong_count(&original));
    drop(shown);
    println!("owners {}", Rc::strong_count(&original));

    let counted_source = Rc::new(11u32);
    let counted: Rc<dyn Debug> = counted_source.clone();
    println!("counted {}", Rc::strong_count(&counted_source));
    drop(counted);
    println!("counted {}", Rc::strong_count(&counted_source));

    let fielded_source = Rc::new(Wrapped(13u32));
    let fielded: Rc<Wrapped<dyn Debug>> = fielded_source.clone();
    println!("fielded {}", Rc::strong_count(&fielded_source));
    drop(fielded);
    println!("fielded {}", Rc::strong_count(&fielded_source));
}
