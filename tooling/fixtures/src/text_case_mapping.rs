//! Case is mapped as Unicode maps it: one character can become several, and a letter's case
//! can depend on where it stands.

pub fn main() {
    println!("{}", "straße".to_uppercase());
    println!("{}", "ﬁx".to_uppercase());
    println!(
        "{} {}",
        "İ".to_lowercase(),
        "İ".to_lowercase().chars().count()
    );
    println!("{}", "ΣΑΣ ΟΔΟΣ".to_lowercase());
    println!("{:?}", 'ß'.to_uppercase().collect::<String>());
    println!("{}", 'ǅ'.to_lowercase());
    println!(
        "{} {}",
        "Hello, Wörld".to_ascii_uppercase(),
        "ÀB".to_ascii_lowercase()
    );
    println!("{}", "ꞵ".to_uppercase());
    println!("{} {}", 'ﬀ'.is_lowercase(), 'Ⅻ'.is_uppercase());
    let mut changed = String::from("Rust Àb");
    changed.as_mut_str().make_ascii_uppercase();
    println!("{changed}");
    changed.as_mut_str().make_ascii_lowercase();
    println!("{changed}");
}
