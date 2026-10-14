//! Text matched against literals, as patterns and with guards.

fn classify(word: &str) -> &'static str {
    match word {
        "" => "empty",
        "yes" | "y" => "agreed",
        "héllo" => "greeting",
        "🦀" => "crab",
        other if other.starts_with('#') => "comment",
        other if other.len() > 5 => "long",
        _ => "other",
    }
}

pub fn main() {
    for word in [
        "", "yes", "y", "héllo", "hello", "🦀", "#note", "lengthy", "no",
    ] {
        println!("{word:?} {}", classify(word));
    }
    let owned = String::from("yes");
    println!("{}", classify(&owned));
    let pair = ("a", 1);
    match pair {
        ("a", 1) => println!("a one"),
        _ => println!("something else"),
    }
    let maybe: Option<&str> = Some("y");
    if let Some("y") = maybe {
        println!("some y");
    }
}
