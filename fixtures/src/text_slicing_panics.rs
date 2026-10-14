//! Text is sliced at character boundaries, and anywhere else is a panic with Rust's message.

pub fn main() {
    let text = "héllo";
    println!("{} {} {}", &text[0..1], &text[1..3], &text[3..]);
    println!("{:?} {:?}", text.get(0..2), text.get(1..3));
    println!("{} {}", text.is_char_boundary(2), text.is_char_boundary(3));
}

pub fn panic_case_inside_a_character() {
    let text = "héllo";
    let end = text.find('l').map_or(0, |index| index - 1);
    println!("{}", &text[0..end]);
}

pub fn panic_case_past_the_end() {
    let text = "abc";
    let end = text.len() + 1;
    println!("{}", &text[..end]);
}

pub fn panic_case_start_after_end() {
    let text = "abcdef";
    let (start, end) = (text.len() - 2, 2);
    println!("{}", &text[start..end]);
}
