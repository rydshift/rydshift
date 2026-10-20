//! A destructor panics while a panic unwinds out of `main`: the process aborts, and reports
//! both panics and the abort.

struct Bomb(u32);

impl Drop for Bomb {
    fn drop(&mut self) {
        println!("drop {}", self.0);
        if self.0 == 2 {
            panic!("bomb {}", self.0);
        }
    }
}

fn main() {
    let _first = Bomb(1);
    let _second = Bomb(2);
    let _third = Bomb(3);
    panic!("first panic");
}
