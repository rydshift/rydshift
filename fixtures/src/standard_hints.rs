//! Standard processor hints preserve the surrounding program's behavior.

pub fn main() {
    println!("before");
    std::hint::spin_loop();
    println!("after");
}
