//! `Eq::assert_receiver_is_total_eq`, deprecated: nothing but where a program's impl of `Eq`
//! writes its own, which a call reaches on the type, through a bound of `Eq`, of `Ord` or of a
//! trait of the program's, and not through a reference, whose impl is the standard library's.

use std::cmp::Ordering;

#[derive(PartialEq, Debug)]
struct Loud(u8);

#[expect(
    internal_eq_trait_method_impls,
    reason = "the fixture holds a hand-written impl of the method"
)]
impl Eq for Loud {
    fn assert_receiver_is_total_eq(&self) {
        println!("loud {} asserts", self.0);
    }
}

impl PartialOrd for Loud {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Loud {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

#[derive(PartialEq, Eq, Debug)]
struct Quiet(u8);

trait Keyed: Eq {}

impl Keyed for Loud {}

#[expect(deprecated, reason = "the fixture calls the deprecated method")]
fn through_eq<T: Eq>(value: &T) {
    value.assert_receiver_is_total_eq();
}

#[expect(deprecated, reason = "the fixture calls the deprecated method")]
fn through_ord<T: Ord>(value: &T) {
    value.assert_receiver_is_total_eq();
}

fn through_keyed<T: Keyed>(value: &T) {
    through_eq(value);
}

fn forwarded<T: Eq>(value: &T) {
    through_eq(value);
    through_eq(&value);
}

fn made() -> Loud {
    println!("made");
    Loud(9)
}

#[expect(deprecated, reason = "the fixture calls the deprecated method")]
pub fn main() {
    Loud(1).assert_receiver_is_total_eq();
    made().assert_receiver_is_total_eq();
    through_eq(&Loud(2));
    through_ord(&Loud(3));
    through_keyed(&Loud(4));
    forwarded(&Loud(5));
    through_eq(&&Loud(6));
    through_eq(&Some(Loud(7)));
    through_eq(&Quiet(8));
    through_eq(&3u8);
    Quiet(10).assert_receiver_is_total_eq();
    println!("{:?}", vec![Loud(11)] == vec![Loud(11)]);
}
