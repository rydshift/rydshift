//! A cloned closure whose single capture is a tuple drops fields cloned before a later field's
//! clone panics, then drops the original capture as the panic unwinds.

static mut PANIC_ON: u8 = 0;

struct Loud(u8);

impl Clone for Loud {
    fn clone(&self) -> Self {
        if self.0 == unsafe { PANIC_ON } {
            panic!("clone of {} panics", self.0);
        }
        println!("clone {}", self.0);
        Self(self.0 + 10)
    }
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn total(values: &(Loud, Loud, Loud)) -> u8 {
    values.0.0 + values.1.0 + values.2.0
}

pub fn main() {
    let values = (Loud(1), Loud(2), Loud(3));
    let closure = move || total(&values);
    let copy = closure.clone();
    println!("totals {} {}", closure(), copy());
    drop(closure);
    println!("original dropped");
    drop(copy);
}

pub fn panic_case_tuple_capture_clone_panics() {
    let values = (Loud(1), Loud(2), Loud(3));
    let closure = move || total(&values);
    unsafe {
        PANIC_ON = 3;
    }
    let _copy = closure.clone();
}
