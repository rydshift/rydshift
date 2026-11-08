//! Owned vector and string capacities in both directions across an island boundary, and those
//! of a vector and a string lent mutably, which the island grows.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

fn roomy() -> (Vec<u32>, Vec<u8>, Vec<()>, String) {
    set_aside!();
    let mut words = Vec::with_capacity(10);
    words.push(4);
    words.push(8);
    let mut bytes = Vec::with_capacity(12);
    bytes.push(3);
    let mut units = Vec::with_capacity(7);
    units.push(());
    let mut text = String::with_capacity(11);
    text.push_str("hi");
    (words, bytes, units, text)
}

fn capacities(words: Vec<u32>, text: String) -> (u64, u64) {
    set_aside!();
    (
        u64::try_from(words.capacity()).unwrap_or(u64::MAX),
        u64::try_from(text.capacity()).unwrap_or(u64::MAX),
    )
}

fn grown(words: &mut Vec<u32>, text: &mut String) -> (u64, u64) {
    set_aside!();
    let before = (
        u64::try_from(words.capacity()).unwrap_or(u64::MAX),
        u64::try_from(text.capacity()).unwrap_or(u64::MAX),
    );
    words.extend([5, 6, 7]);
    text.push_str(" and more");
    before
}

pub fn main() {
    let (mut words, mut bytes, mut units, mut text) = roomy();
    println!(
        "returned: {} {} {} {}",
        words.capacity(),
        bytes.capacity(),
        units.capacity(),
        text.capacity()
    );
    words.push(12);
    bytes.push(6);
    units.push(());
    text.push('!');
    println!(
        "after push: {} {} {} {}",
        words.capacity(),
        bytes.capacity(),
        units.capacity(),
        text.capacity()
    );

    let mut given_words = Vec::with_capacity(17);
    given_words.push(1);
    let mut given_text = String::with_capacity(19);
    given_text.push_str("sent");
    println!("received: {:?}", capacities(given_words, given_text));

    let mut lent_words = Vec::with_capacity(3);
    lent_words.push(1);
    let mut lent_text = String::with_capacity(5);
    lent_text.push_str("lent");
    let before = grown(&mut lent_words, &mut lent_text);
    println!(
        "lent: {before:?} then {} {} {lent_words:?} {lent_text:?}",
        lent_words.capacity(),
        lent_text.capacity()
    );
}
