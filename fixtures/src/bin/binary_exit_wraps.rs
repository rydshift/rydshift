//! An exit status is what the operating system keeps of it: its low eight bits.

fn main() {
    let requested: i32 = "258".parse().unwrap_or(0);
    println!("exiting with {requested}");
    std::process::exit(requested);
}
