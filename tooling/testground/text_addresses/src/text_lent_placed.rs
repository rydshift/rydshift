//! Covers: fixtures_text_addresses::lent_text.
//! Text lent to island functions that read its address: it lies where the program has it, a
//! piece of a string as far into it as there, a literal's pieces too, and text lent again where
//! it was the first time; also where another crate's code the island calls relates two pieces.

use fixtures_islands_plain_dependency::Offset;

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

/// How far into `whole` `piece` starts, as another crate's code tells by their addresses.
pub fn offset_told(whole: &str, piece: &str) -> usize {
    set_aside!();
    whole.offset(piece)
}

/// Where text lent starts, by its address in the island.
pub fn start_of(text: &str) -> usize {
    set_aside!();
    text.as_ptr() as usize
}

/// How far into `whole` `piece` starts, in elements.
pub fn elements_in(whole: &[u32], piece: &[u32]) -> usize {
    set_aside!();
    (piece.as_ptr() as usize).wrapping_sub(whole.as_ptr() as usize) / size_of::<u32>()
}

/// Whether a vector's elements are where the slice of it is, both read in one call that also
/// takes text, so none of them crosses as itself.
#[expect(
    clippy::ptr_arg,
    reason = "the island function reads where the owned buffer lies, which only a reference to it lends"
)]
pub fn same_buffer(name: &str, held: &Vec<u16>, slice: &[u16]) -> String {
    set_aside!();
    format!("{name} {} {}", held.as_ptr() == slice.as_ptr(), held.len())
}

/// Reverses `changed` where it is, and says where that was.
pub fn reversed_at(changed: &mut [u32]) -> usize {
    set_aside!();
    changed.reverse();
    changed.as_ptr() as usize
}

/// Whether a string's text is where `text` is, which it was made of.
#[expect(
    clippy::ptr_arg,
    reason = "the island function reads where the owned buffer lies, which only a reference to it lends"
)]
pub fn same_text(string: &String, text: &str) -> bool {
    set_aside!();
    string.as_ptr() == text.as_ptr()
}

/// Raises `changed` where it is, and says where that was.
pub fn raised_at(changed: &mut str) -> usize {
    set_aside!();
    changed.make_ascii_uppercase();
    changed.as_ptr() as usize
}

/// The elements after the first, which lie where they do in what was lent.
pub fn rest(whole: &[u32]) -> &[u32] {
    set_aside!();
    whole.get(1..).unwrap_or_default()
}

/// How far into `whole` `piece` starts, of elements that own memory.
pub fn names_in(whole: &[String], piece: &[String]) -> usize {
    set_aside!();
    let bytes = (piece.as_ptr() as usize).wrapping_sub(whole.as_ptr() as usize);
    bytes / size_of::<String>()
}

pub fn main() {
    let placed = String::from("placed text");
    println!("{}", offset_in(&placed, &placed[7..]));
    println!(
        "{}",
        offset_in(placed.as_str(), placed.trim_start_matches('p'))
    );
    println!("{}", offset_told(&placed, &placed[4..]));
    let literal = "literal";
    println!("{}", offset_in(literal, &literal[3..]));
    let other = String::from("other");
    let first = start_of(&placed);
    let between = start_of(&other);
    println!("{} {}", first == start_of(&placed), first == between);
    let mut numbers = vec![1u32, 2, 3, 4];
    println!("{}", elements_in(&numbers, &numbers[..]));
    let shorts = vec![5u16, 6, 7];
    println!("{}", same_buffer("shorts", &shorts, &shorts));
    let at = reversed_at(&mut numbers);
    println!("{} {numbers:?}", at == reversed_at(&mut numbers));
    println!("{}", same_text(&placed, &placed));
    let mut raised = String::from("raised");
    let first = raised_at(&mut raised);
    println!("{} {raised}", first == raised_at(&mut raised));
    let after = rest(&numbers);
    println!("{} {after:?}", elements_in(&numbers, after));
    println!("{}", elements_in(&numbers, &numbers[2..]));
    let names = vec![
        String::from("one"),
        String::from("two"),
        String::from("three"),
    ];
    println!("{}", names_in(&names, &names[1..]));
}
