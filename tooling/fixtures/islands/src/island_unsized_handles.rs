//! A dependency's types whose size only a pointer to them knows, which stay in the program's
//! island: one that ends in bytes, as winnow's `BStr` does, made of bytes the program lends and
//! kept as long as what is shown borrows them, shown again at an address within it, measured
//! through its trait's impl for a reference to it, and given in its box, changed and dropped
//! there; and one that ends in a trait object. Each is held by its address and its pointer's
//! metadata, the length or the vtable. Each is shared in an `Rc` or an `Arc` the island makes and
//! one the program makes of its box, which the island holds as the box it keeps it in, and a weak
//! reference to one dropped before the island saw it is one to nothing there too.

use std::rc::Rc;
use std::sync::Arc;

use fixtures_islands_handle_dependency::{
    Described, Measured, Spelled, alive_spelled, counted_spelled, held_spelled, lingering,
    sent_described, shared_described,
};

pub fn main() {
    let bytes = *b"spelled";
    let spelled = Spelled::new(&bytes);
    let tail = spelled.tail(3);
    println!("{} {} {}", spelled.text(), tail.text(), (&tail).measure());
    let mut boxed = Spelled::boxed("loud");
    boxed.shout();
    println!("{} {}", boxed.text(), (&&*boxed).measure());
    drop(boxed);
    let described = Described::boxed(7);
    println!("{}", described.text());
    counted();
    shared();
}

fn counted() {
    let counted = counted_spelled("counted");
    let other = Rc::clone(&counted);
    println!("{} {}", held_spelled(&counted), Rc::strong_count(&other));
    let weak = Rc::downgrade(&counted);
    drop(counted);
    println!("{}", alive_spelled(&weak));
    drop(other);
    println!("{}", alive_spelled(&weak));
    let made: Rc<Spelled> = Rc::from(Spelled::boxed("made"));
    println!("{}", held_spelled(&made));
    let unseen: Rc<Spelled> = Rc::from(Spelled::boxed("unseen"));
    let gone = Rc::downgrade(&unseen);
    drop(unseen);
    println!("{}", alive_spelled(&gone));
    drop(made);
    println!("counted");
}

fn shared() {
    let shared = shared_described(3);
    println!("{}", sent_described(&shared));
    let made: Arc<Described> = Arc::from(Described::boxed(5));
    println!("{}", sent_described(&made));
    let unseen: Arc<Described> = Arc::from(Described::boxed(4));
    let gone = Arc::downgrade(&unseen);
    drop(unseen);
    println!("{}", lingering(&gone));
    println!("shared");
}
