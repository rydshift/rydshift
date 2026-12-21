//@ backend: typescript
// TypeScript holds text as a string, which keeps where it lies only where a shared reference to it
// is made of a string, a literal or a range, trim or split of such text. A line the iterator of
// lines gives is not, and text lent to change is the string it is of, which has no address.

pub fn first_line(text: &str) -> String {
    match text.lines().next() {
        //~^ ERROR rydshift: a raw pointer, or a trait object, made of a place TypeScript holds by value and cannot name, in a crate that reads the address of a pointer to what it points at
        Some(line) => format!("{line:p}"),
        None => String::new(),
    }
}

pub fn changed(text: &mut str) -> String {
    format!("{text:p}")
    //~^ ERROR rydshift: this reads the address a raw pointer holds, and what it points at is a value TypeScript holds by value, which has no address
}
