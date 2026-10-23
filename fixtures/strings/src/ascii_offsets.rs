//! Every offset into ASCII text, measured in code units, as Rust measures it in bytes: lengths,
//! searches, slices, boundaries, and what a `String` is changed at.

pub fn main() {
    let text = "the quick brown fox";
    println!(
        "{} {:?} {:?}",
        text.len(),
        text.find("quick"),
        text.rfind('o')
    );
    println!("{:?} {:?}", &text[4..9], text.get(10..15));
    println!("{} {}", text.is_char_boundary(3), text.is_char_boundary(40));
    let indices: Vec<(usize, char)> = text.char_indices().filter(|(_, c)| *c == 'o').collect();
    println!("{indices:?}");
    let matched: Vec<(usize, &str)> = text.match_indices("o").collect();
    println!("{matched:?}");
    println!("{:?} {:?}", text.split_at(9), text.split_once(' '));
    let mut owned = String::from(text);
    owned.insert(3, ',');
    owned.insert_str(0, ">> ");
    println!("{owned} {}", owned.remove(5));
    owned.truncate(10);
    let drained: String = owned.drain(3..6).collect();
    println!("{owned:?} {drained:?} {:?}", owned.split_off(4));
    println!(
        "{} {}",
        text.floor_char_boundary(30),
        text.ceil_char_boundary(2)
    );
}

pub fn panic_case_past_the_end() {
    let text = "short";
    println!("{}", &text[2..std::hint::black_box(9)]);
}
