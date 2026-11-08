//! A concrete bound declared by a trait is proved where written and occupies no witness member.

trait Concrete
where
    u8: Default,
{
    fn value() -> u8 {
        u8::default()
    }
}

impl Concrete for () {}

pub fn main() {
    println!("{}", <() as Concrete>::value());
}
