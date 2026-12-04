use island_linked_sealed::{Tagged, View};

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

fn doubled(tagged: Tagged<u32>) -> u32 {
    //~^ ERROR rydshift: raw pointers need an island, and `doubled` cannot be one: its parameter `tagged` is a `Tagged<u32>`, which is a type of another crate that this crate cannot build
    set_aside!();
    tagged.value * 2
}

fn length(view: View<'_>) -> usize {
    //~^ ERROR rydshift: raw pointers need an island, and `length` cannot be one: its parameter `view` is a `View<'_>`, which is a type of another crate that this crate cannot build
    set_aside!();
    view.text.len()
}

fn main() {
    let tagged = Tagged::new(4);
    println!("{} {}", doubled(tagged), tagged.mark());
    let view = View::new("text");
    println!("{} {}", length(view), view.start());
}
