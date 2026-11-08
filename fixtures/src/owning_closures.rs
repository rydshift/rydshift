//! Closures that own a value with a destructor: dropped with the closure, dropped by a call that
//! consumes it once the call ends, moved out of by the body, and boxed or borrowed as `dyn Fn`.

use std::pin::Pin;
use std::rc::Rc;

#[derive(Clone)]
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

/// The name of `noisy`, read through the whole value, so a closure that calls it captures all of
/// it rather than the field alone.
fn name(noisy: &Noisy) -> &'static str {
    noisy.0
}

fn tuple_name(held: &(Noisy, String)) -> (&'static str, usize) {
    (held.0.0, held.1.len())
}

fn call_twice(callback: &mut dyn FnMut() -> usize) -> usize {
    callback() + callback()
}

fn call_shared(callback: &dyn Fn(i32) -> i32) -> i32 {
    callback(1) + callback(2)
}

fn consume(callback: Box<dyn FnOnce() -> &'static str>) -> &'static str {
    let given = callback();
    println!("consumed");
    given
}

pub fn main() {
    let counted: Rc<dyn Fn(i32) -> i32> = Rc::new(|value| value + 1);
    println!("counted {}", counted(4));
    let pinned: Pin<Box<dyn Fn(i32) -> i32>> = Box::pin(|value| value + 2);
    drop(pinned);
    println!("pinned");

    // Dropped with the closure, which nothing calls.
    {
        let held = Noisy("uncalled");
        let closure = move || name(&held).len();
        println!("made");
        let _ = &closure;
    }
    // Called through `FnMut`, then dropped where its scope ends.
    {
        let held = Noisy("called");
        let mut count = 0;
        let mut closure = move || {
            count += 1;
            name(&held).len() + count
        };
        println!("{}", call_twice(&mut closure));
    }
    // A call that consumes the closure drops what it holds once the call ends.
    {
        let held = Noisy("consumed");
        let closure = move || name(&held).len();
        let consume_once = |callback: Box<dyn FnOnce() -> usize>| callback();
        println!("{}", consume_once(Box::new(closure)));
        println!("after the call");
    }
    // The body moves its capture out, so the closure has nothing left to drop.
    {
        let held = Noisy("moved");
        let closure = move || {
            let taken = held;
            println!("took {}", taken.0);
            taken.0
        };
        println!("{}", consume(Box::new(closure)));
    }
    // A borrowed closure, and a function, as `&dyn Fn`.
    {
        let held = Noisy("borrowed");
        let closure = move |value: i32| value * name(&held).len() as i32;
        println!("{}", call_shared(&closure));
        fn doubled(value: i32) -> i32 {
            value * 2
        }
        println!("{}", call_shared(&doubled));
    }
    // Boxed and kept, then dropped with the vector.
    {
        let mut callbacks: Vec<Box<dyn Fn() -> String>> = Vec::new();
        for label in ["first", "second"] {
            let held = Noisy(label);
            callbacks.push(Box::new(move || format!("ran {}", name(&held))));
        }
        for callback in &callbacks {
            println!("{}", callback());
        }
    }
    // Cloning the closure clones a tuple capture field by field.
    {
        let held = (Noisy("tuple"), String::from("value"));
        let closure = move || tuple_name(&held);
        let cloned = closure.clone();
        println!("{:?} {:?}", closure(), cloned());
    }
    println!("done");
}

/// A panic in a closure that owns a value: the closure's capture is dropped as it unwinds.
pub fn panic_case_closure_body() {
    let held = Noisy("unwound");
    let closure = move || -> usize {
        if name(&held).len() > 2 {
            panic!("the closure panicked");
        }
        0
    };
    println!("{}", closure());
}
