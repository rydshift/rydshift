//! Bytes as Foundation's `Data`, each way.

use rydshift::apple::host::Platform;

use crate::foundation::NsData;

pub fn main() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    let data = NsData::new(platform, b"hi");
    println!("{}", data.length());
    println!("{}", data.base64_encoded_string());
    println!("{:?}", data.base64_encoded_data());
    println!(
        "{:?}",
        NsData::from_base64(platform, "aGk=").map(|decoded| decoded.length())
    );
    println!("{}", NsData::from_base64(platform, "!!").is_none());
}
