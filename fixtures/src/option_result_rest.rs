//! The rest of `Option` and `Result`: what each method gives and what it leaves.

fn parse(text: &str) -> Result<i32, String> {
    text.parse::<i32>()
        .map_err(|error| format!("{text}: {error}"))
}

pub fn main() {
    let some = "2".parse::<i32>().ok();
    let none: Option<i32> = None;
    println!(
        "{:?} {:?} {:?}",
        some.zip(Some('a')),
        some.xor(none),
        none.xor(Some(5))
    );
    println!(
        "{:?} {:?}",
        none.or_else(|| some.map(|value| value + 7)),
        some.filter(|value| *value > 5)
    );
    println!(
        "{:?} {:?}",
        some.ok_or_else(|| "missing".to_uppercase()),
        none.ok_or("missing")
    );
    println!(
        "{} {}",
        some.map_or(0, |value| value * 3),
        none.map_or_else(|| -1, |value| value * 3)
    );
    println!(
        "{:?}",
        some.and_then(|value| if value > 1 { Some(value * 10) } else { None })
    );
    let mut slot: Option<i32> = None;
    *slot.get_or_insert_with(|| some.unwrap_or(0) * 2) += 1;
    let before = slot;
    let replaced = slot.replace(7);
    println!("{before:?} {replaced:?} {slot:?}");
    let taken = slot.take();
    println!("{taken:?} {slot:?}");
    let inserted = *slot.insert(3);
    println!("{inserted} {slot:?}");
    let good = parse("12");
    let bad = parse("x1");
    println!(
        "{:?} {:?} {:?} {:?}",
        good.as_ref().ok(),
        bad.as_ref().err(),
        good.is_ok(),
        bad.is_err()
    );
    println!(
        "{:?}",
        good.clone()
            .and_then(|value| parse(&(value * 2).to_string()))
    );
    println!("{:?}", bad.clone().or_else(|_| parse("0")));
    println!(
        "{} {}",
        bad.clone().unwrap_or_default(),
        good.clone().unwrap_or(5)
    );
    println!("{:?}", good.iter().chain(bad.iter()).collect::<Vec<_>>());
    let collected: Result<Vec<i32>, String> =
        ["1", "2", "3"].iter().map(|text| parse(text)).collect();
    let failed: Result<Vec<i32>, String> = ["1", "q", "z"].iter().map(|text| parse(text)).collect();
    println!("{collected:?} {failed:?}");
    let options: Option<Vec<i32>> = [Some(1), None].into_iter().collect();
    println!("{options:?}");
    println!("{:?}", Some(Ok::<i32, String>(3)).transpose());
}

pub fn panic_case_expect_err() {
    let value = parse("3");
    let _ = value.expect_err("wanted an error");
}

pub fn panic_case_unwrap_err() {
    let value = parse("4");
    let _ = value.unwrap_err();
}
