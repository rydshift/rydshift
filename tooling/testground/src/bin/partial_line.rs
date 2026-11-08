//! Covers: fixtures::bin::binary_partial_line.
//! What is printed without a newline before the program exits is still written, after what the
//! program wrote to stderr.

fn main() {
    print!("first line\nno newline yet");
    eprintln!("to stderr");
    print!(" then more");
    std::process::exit(3);
}
