use std::collections::BTreeMap;

fn char_ranges() {
    let letters: String = ('a'..='e').collect();
    let backwards: Vec<char> = ('a'..'e').rev().collect();
    println!("chars = {letters} {backwards:?}");
    for letter in 'x'..='z' {
        print!("{letter}");
    }
    println!();
    println!(
        "contains = {} {} {}",
        ('b'..='y').contains(&'q'),
        ('b'..'y').contains(&'y'),
        ('1'..='8').contains(&'x')
    );
    let mut ages = BTreeMap::new();
    for (name, age) in [("ann", 31), ("bob", 25), ("cy", 40), ("dee", 19)] {
        ages.insert(name, age);
    }
    println!("range = {:?}", ages.range("b".."d").collect::<Vec<_>>());
    println!("from = {:?}", ages.range("cy"..).collect::<Vec<_>>());
    println!("to = {:?}", ages.range(..="bob").collect::<Vec<_>>());
    println!("words = {}", ("apple".."melon").contains(&"kiwi"));
}

fn bounds() {
    let digits = '0'..='9';
    println!("bounds = {} {}", digits.is_empty(), digits.contains(&'5'));
    let empty = 'z'..'a';
    println!("empty = {} {}", empty.is_empty(), empty.count());
    let astral: Vec<char> = ('\u{ffff}'..='\u{10001}').collect();
    println!(
        "astral = {astral:?} {}",
        ('\u{ffff}'..='\u{10001}').contains(&'\u{10000}')
    );
    let gap: Vec<u32> = ('\u{d7fe}'..='\u{e001}')
        .map(|scalar| scalar as u32)
        .collect();
    println!("gap = {gap:?}");
    let mut letters = 'a'..;
    println!("from = {:?} {:?}", letters.next(), letters.nth(2));
    let stepped: String = ('a'..='z').step_by(5).collect();
    println!("stepped = {stepped} {}", ('a'..='z').count());
}

pub fn main() {
    char_ranges();
    bounds();
}
