use island_linked_sealed::{Level, Sample};

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

fn doubled(sample: Sample) -> u32 {
    //~^ ERROR rydshift: raw pointers need an island, and `doubled` cannot be one: its parameter `sample` is a `Sample`, which is a type of another crate that this crate cannot build
    set_aside!();
    sample.value * 2
}

fn high(level: Level) -> bool {
    //~^ ERROR rydshift: raw pointers need an island, and `high` cannot be one: its parameter `level` is a `Level`, which is a type of another crate that this crate cannot build
    set_aside!();
    level == Level::High
}

fn main() {
    let sample = Sample::new(4);
    println!("{} {}", doubled(sample), sample.taken());
    println!("{}", high(Level::Low));
}
