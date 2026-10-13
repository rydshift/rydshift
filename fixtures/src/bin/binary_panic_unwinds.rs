struct Guard(&'static str);

impl Drop for Guard {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

fn check(value: i32) -> i32 {
    let _guard = Guard("check");
    if value > 5 {
        panic!("bad value {value}");
    }
    value
}

fn main() {
    let _outer = Guard("outer");
    println!("checked {}", check(3));
    println!("checked {}", check(7));
}
