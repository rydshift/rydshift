//! Bytes as Foundation's `Data`, each way.

use rydshift::apple::foundation::{
    NsData, NsDataBase64DecodingOptions, NsDataBase64EncodingOptions,
};
use rydshift::apple::host::Platform;

pub fn main() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    let data = NsData::with_data(platform, b"hi");
    println!("{}", data.length());
    println!(
        "{}",
        data.base64_encoded_string(NsDataBase64EncodingOptions(0))
    );
    println!(
        "{:?}",
        data.base64_encoded_data(NsDataBase64EncodingOptions(0))
    );
    let decoded = |text: &str| {
        NsData::with_base64_encoded_options_str(platform, text, NsDataBase64DecodingOptions(0))
    };
    println!("{:?}", decoded("aGk=").map(|decoded| decoded.length()));
    println!("{}", decoded("!!").is_none());
}
