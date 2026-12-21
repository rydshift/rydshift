//! Text lent to island functions that read its address: it lies where the program has it, a
//! piece of a string as far into it as there, a literal's pieces too, and text lent again where
//! it was the first time.

/// Makes a raw pointer, which is what sets the function around it aside.
macro_rules! set_aside {
    () => {
        let _ = std::ptr::null::<u8>().wrapping_add(0);
    };
}

/// How far into `whole` `piece` starts, by their addresses.
pub fn offset_in(whole: &str, piece: &str) -> usize {
    set_aside!();
    (piece.as_ptr() as usize).wrapping_sub(whole.as_ptr() as usize)
}

/// Where text lent starts, by its address in the island.
pub fn start_of(text: &str) -> usize {
    set_aside!();
    text.as_ptr() as usize
}

pub fn main() {
    let placed = String::from("placed text");
    println!("{}", offset_in(&placed, &placed[7..]));
    println!(
        "{}",
        offset_in(placed.as_str(), placed.trim_start_matches('p'))
    );
    let literal = "literal";
    println!("{}", offset_in(literal, &literal[3..]));
    let other = String::from("other");
    let first = start_of(&placed);
    let between = start_of(&other);
    println!("{} {}", first == start_of(&placed), first == between);
}
