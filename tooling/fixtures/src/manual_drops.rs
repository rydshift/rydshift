//! `ManuallyDrop::drop`, which runs the drop glue of what a slot holds where it is, and
//! `ManuallyDrop::take`, which moves it out for its new owner to drop: of a value, a vector, a
//! counted pointer, through generic code, and in a `Drop` impl that orders its fields' drops.

use std::mem::ManuallyDrop;
use std::rc::Rc;

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Ordered {
    first: ManuallyDrop<Noisy>,
    second: ManuallyDrop<Noisy>,
    kept: Noisy,
}

impl Drop for Ordered {
    fn drop(&mut self) {
        println!("ordering beside {}", self.kept.0);
        // SAFETY: each field is dropped or taken once, here, and never read after.
        unsafe { ManuallyDrop::drop(&mut self.second) };
        // SAFETY: as above.
        let first = unsafe { ManuallyDrop::take(&mut self.first) };
        println!("took {}", first.0);
    }
}

fn release<T>(slot: &mut ManuallyDrop<T>) {
    // SAFETY: every caller drops the slot once and never reads it after.
    unsafe { ManuallyDrop::drop(slot) };
}

pub fn main() {
    let mut slot = ManuallyDrop::new(Noisy("slot"));
    println!("before");
    // SAFETY: the slot is never read after.
    unsafe { ManuallyDrop::drop(&mut slot) };
    println!("after");
    let mut vector = ManuallyDrop::new(vec![Noisy("a"), Noisy("b")]);
    // SAFETY: as above.
    unsafe { ManuallyDrop::drop(&mut vector) };
    let ordered = Ordered {
        first: ManuallyDrop::new(Noisy("first")),
        second: ManuallyDrop::new(Noisy("second")),
        kept: Noisy("kept"),
    };
    drop(ordered);
    let mut taken = ManuallyDrop::new(String::from("taken"));
    // SAFETY: as above.
    let owned = unsafe { ManuallyDrop::take(&mut taken) };
    println!("{owned}");
    let mut generic = ManuallyDrop::new(Noisy("generic"));
    release(&mut generic);
    let shared = Rc::new(5);
    let mut extra = ManuallyDrop::new(Rc::clone(&shared));
    println!("counted {}", Rc::strong_count(&shared));
    release(&mut extra);
    println!("counted {}", Rc::strong_count(&shared));
    let never = ManuallyDrop::new(Noisy("never"));
    println!("kept {}", never.0);
}
