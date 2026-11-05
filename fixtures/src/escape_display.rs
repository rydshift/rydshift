//! `Display` and `Clone` of `char::escape_debug` and `str::escape_debug`: each writes what it has
//! left without stepping it, a `char` written as it is is written whole however far it was
//! stepped, and padding is not applied.

pub fn main() {
    println!("{}", '\n'.escape_debug());
    println!("{}", 'é'.escape_debug());
    println!("{}", '\u{301}'.escape_debug());
    println!("[{:>6}]", 'q'.escape_debug());
    println!("[{:>6}]", '\t'.escape_debug());

    let mut literal = 'a'.escape_debug();
    println!("{:?} [{literal}] {:?}", literal.next(), literal.size_hint());
    println!("{:?} [{literal}]", literal.next());

    let mut escaped = '"'.escape_debug();
    println!("{:?} [{escaped}] {:?}", escaped.next(), escaped.size_hint());
    let copy = escaped.clone();
    println!("{:?} [{escaped}] [{copy}]", escaped.next());

    let mut text = "a\"b\n\u{7f}".escape_debug();
    println!("{text} {:?}", text.size_hint());
    text.next();
    text.next();
    println!("[{text}] {:?}", text.size_hint());
    let rest = text.clone();
    println!("{:?}", text.collect::<String>());
    println!("[{rest}] {:?}", rest.size_hint());
    println!("[{:>9}]", "x\ty".escape_debug());
}
