//! A clone of a closure holds clones of what the closure took, as they are when it is cloned:
//! each goes on from there on its own. A closure that only borrows, or holds only `Copy` values
//! it never changes, is one a clone can share.

static mut PANIC_ON: u32 = 0;

/// Says when it is cloned and dropped, and panics when cloned as the one set.
#[derive(Debug)]
struct Loud(u32);

impl Clone for Loud {
    fn clone(&self) -> Loud {
        if self.0 == unsafe { PANIC_ON } {
            panic!("clone of {} panics", self.0);
        }
        println!("clone {}", self.0);
        Loud(self.0 + 100)
    }
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn twice<F: FnMut() -> u32 + Clone>(mut call: F) -> (u32, u32, u32) {
    let first = call();
    let mut copy = call.clone();
    (first, call(), copy())
}

/// A clone through a bound, as generic code makes one.
fn duplicate<F: Clone>(call: &F) -> F {
    call.clone()
}

pub fn main() {
    let mut count = 0;
    let tag = String::from("n");
    let mut counter = move || {
        count += 1;
        format!("{tag}{count}")
    };
    counter();
    let mut copy = duplicate(&counter);
    println!("{} {} {} outer {count}", counter(), copy(), copy());
    println!(
        "{:?}",
        twice(move || {
            count += 10;
            count
        })
    );
    let label = String::from("label");
    let labelled = move || {
        let length = label.len();
        format!("{label}:{length}")
    };
    let other = duplicate(&labelled);
    println!("{} {}", labelled(), other());
    let loud = Loud(3);
    let held = move || {
        let loud = &loud;
        loud.0
    };
    let copy = duplicate(&held);
    println!("{} {}", held(), copy());
    drop(held);
    println!("first dropped");
    drop(copy);
    let shared = 5;
    let reads = || shared + 1;
    let again = duplicate(&reads);
    println!("{} {}", reads(), again());
}

/// A clone that panics drops the parts it already cloned, the last first.
pub fn panic_case_clone_panics() {
    let first = Loud(1);
    let second = Loud(2);
    let third = Loud(3);
    let held = move || {
        let all = (&first, &second, &third);
        all.0.0 + all.1.0 + all.2.0
    };
    unsafe {
        PANIC_ON = 3;
    }
    let _copy = duplicate(&held);
}
