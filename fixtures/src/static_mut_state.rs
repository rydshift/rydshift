//! A `static mut` is one place of the program, read and written in place by every module that
//! reaches it.

static mut COUNTER: u32 = 0;
static mut LABEL: &str = "start";
static mut TOTALS: [u64; 3] = [0; 3];

mod other {
    pub static mut SHARED: i64 = -1;

    pub fn bump() -> i64 {
        unsafe {
            SHARED += 10;
            SHARED
        }
    }
}

fn count() -> u32 {
    unsafe {
        COUNTER += 1;
        COUNTER
    }
}

pub fn main() {
    println!("{} {} {}", count(), count(), count());
    unsafe {
        LABEL = "changed";
    }
    let label = unsafe { LABEL };
    println!("{label}");
    unsafe {
        TOTALS[1] = 7;
        TOTALS[2] += 5;
    }
    let totals = unsafe { TOTALS };
    println!("{totals:?}");
    println!("{}", other::bump());
    unsafe {
        other::SHARED = 100;
    }
    println!("{}", other::bump());
}
