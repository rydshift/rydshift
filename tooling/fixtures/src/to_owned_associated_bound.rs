//! The owned type of a `ToOwned` bound can use its declared `Borrow` implementation.

use std::borrow::Cow;
use std::borrow::{Borrow, ToOwned};

struct Borrowed(u8);

struct Owned(Borrowed);

impl Borrow<Borrowed> for Owned {
    fn borrow(&self) -> &Borrowed {
        if self.0.0 == 0 {
            panic!("borrow failed");
        }
        &self.0
    }
}

impl ToOwned for Borrowed {
    type Owned = Owned;

    fn to_owned(&self) -> Owned {
        Owned(Borrowed(self.0 + 1))
    }
}

fn borrowed<Value: ToOwned + ?Sized>(owned: &Value::Owned) -> &Value {
    owned.borrow()
}

fn made<Value: ToOwned + ?Sized>(value: &Value) -> Value::Owned {
    value.to_owned()
}

pub fn main() {
    let owned = String::from("owned");
    println!("{}", borrowed::<str>(&owned));
    let local = made(&Borrowed(4));
    println!("{} {}", local.0.0, borrowed::<Borrowed>(&local).0);
}

pub fn panic_case_local_borrow() {
    let cow: Cow<'_, Borrowed> = Cow::Owned(Owned(Borrowed(0)));
    let _ = &*cow;
}
