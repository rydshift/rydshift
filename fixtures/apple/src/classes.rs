//! Classes: one changed through a shared reference, as an object is, cast up and down, and told
//! apart from another by identity.

use rydshift::apple::foundation::NsNumber;
use rydshift::apple::host::Platform;

use crate::bound::{NsMutableString, NsString};

pub fn main() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    let mutable = NsMutableString::new(platform);
    mutable.append("ab");
    mutable.append("cd");
    let upcast = mutable.as_ns_string();
    println!("{} {}", upcast.length(), upcast.uppercased());
    println!("{}", upcast.identical(&mutable.as_ns_string()));
    println!("{}", upcast.identical(&upcast.clone()));
    let other = NsString::with_string(platform, "abcd");
    println!("{}", upcast.identical(&other));
    println!(
        "{}",
        NsMutableString::downcast(&upcast.as_ns_object()).is_some()
    );
    println!(
        "{}",
        NsMutableString::downcast(&other.as_ns_object()).is_some()
    );
    let object = NsNumber::with_value_isize(platform, 7).as_ns_object();
    println!("{}", NsNumber::downcast(&object).is_some());
    println!("{}", NsString::downcast(&object).is_some());
}
