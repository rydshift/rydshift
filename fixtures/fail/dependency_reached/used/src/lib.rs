// A dependency with items that cannot be translated. Only those the package reaches, directly or
// through another item, are reported, and the rest of the crate is translated.

pub fn spawned() -> u32 {
    std::thread::spawn(|| 1).join().unwrap_or(0)
}

pub fn calls_spawned() -> u32 {
    spawned() + 1
}

pub fn unreached() -> u32 {
    std::thread::spawn(|| 2).join().unwrap_or(0)
}

pub fn fine() -> u32 {
    7
}
