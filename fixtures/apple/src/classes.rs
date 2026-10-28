//! Classes: one changed through a shared reference, as an object is, cast up and down, and told
//! apart from another by identity.

use rydshift::apple::host::Platform;

use crate::foundation::{NsMutableString, NsNumber, NsString};

pub fn main() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    let mutable = NsMutableString::new(platform, "ab");
    mutable.append("cd");
    let upcast = mutable.as_string();
    println!("{} {}", upcast.length(), upcast.uppercased());
    println!("{}", upcast.identical(&mutable.as_string()));
    println!("{}", upcast.identical(&upcast.clone()));
    let other = NsString::new(platform, "abcd");
    println!("{}", upcast.identical(&other));
    println!("{}", upcast.as_mutable().is_some());
    println!("{}", other.as_mutable().is_some());
    let object = NsNumber::new(platform, 7).as_object();
    println!("{}", object.as_number().is_some());
    println!("{}", object.as_string().is_some());
}
