pub fn main() {
    let mut text = String::from("héllo wörld");
    text.insert_str(0, ">> ");
    println!("{text}");
    println!("{:?} {:?}", text.pop(), text.remove(0));
    text.retain(|character| character != 'l');
    println!("{text}");
    let tail = text.split_off(5);
    println!("[{text}] [{tail}]");
    let mut source = String::from("abcdefgh");
    let drained: String = source.drain(2..5).collect();
    println!("[{drained}] [{source}]");
    let mut empty = String::new();
    println!("{:?}", empty.pop());
    empty.push('z');
    println!("{}", empty.as_mut_str().len());
    println!(
        "{} {}",
        "xxabcxx".trim_start_matches('x'),
        "xxabcxx".trim_end_matches("xx")
    );
    println!(
        "{} {}",
        "123abc456".trim_start_matches(char::is_numeric),
        "123abc456".trim_end_matches(|character: char| character.is_ascii_digit())
    );
    println!(
        "{:?} {:?} {:?}",
        char::from_u32(0x41),
        char::from_u32(0xD800),
        std::char::from_u32(0x1F600)
    );
    println!(
        "{:?} {:?}",
        char::from_digit(7, 10),
        std::char::from_digit(11, 16)
    );
}
