//! Default methods of traits that stand for platform protocols, called from Rust.

#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "Foundation.URLSessionDelegate")
)]
trait Delegate: Sized + 'static {
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "defaulted()"))]
    fn defaulted(&self) -> u32 {
        7
    }
}

struct Plain;

impl Delegate for Plain {}

struct Wrapper<T>(T);

impl<T: 'static> Delegate for Wrapper<T> {}

fn through<T: Delegate>(value: &T) -> u32 {
    value.defaulted()
}

pub fn main() {
    let wrapped = Wrapper(11_u32);
    println!(
        "{} {} {} {}",
        Plain.defaulted(),
        through(&Plain),
        wrapped.defaulted(),
        through(&wrapped)
    );
}
