struct Guard(&'static str);

impl Drop for Guard {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

fn leave(code: i32) -> ! {
    println!("leaving with {code}");
    std::process::exit(code)
}

fn main() {
    let _outer = Guard("outer");
    {
        let _inner = Guard("inner");
    }
    leave(2);
}
