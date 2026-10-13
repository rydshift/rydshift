pub fn spawned() -> i32 {
    let handle = std::thread::spawn(|| 40 + 2);
    //~^ ERROR rydshift: `std::thread::functions::spawn` is not supported
    //~^^ ERROR rydshift: the type `std::thread::JoinHandle<i32>` is not supported
    handle.join().unwrap_or(0)
    //~^ ERROR rydshift: `std::thread::join_handle::JoinHandle::join` is not supported
    //~^^ ERROR rydshift: the type `dyn std::any::Any + std::marker::Send` is not supported
}
