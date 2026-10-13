//~ ERROR `std::thread::functions::spawn` is not supported
pub fn spawned() -> i32 {
    let handle = std::thread::spawn(|| 40 + 2);
    handle.join().unwrap_or(0)
}
