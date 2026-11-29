//! A tuple crosses as Swift's tuple of its parts, each way: a UUID made of its sixteen bytes, and
//! the bytes of one read back.

use rydshift::apple::foundation::Uuid;
use rydshift::apple::host::Platform;

pub fn main() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    let made = Uuid::with_uuid(
        platform,
        (
            0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc, 0xde, 0xf0, 0x01, 0x23, 0x45, 0x67, 0x89, 0xab,
            0xcd, 0xef,
        ),
    );
    println!("{}", made.uuid_string());
    let bytes = made.uuid();
    println!("{} {} {}", bytes.0, bytes.7, bytes.15);
    let parsed = Uuid::with_uuid_string(platform, "E621E1F8-C36C-495A-93FC-0C247A3E6E5F");
    println!("{:?}", parsed.map(|uuid| uuid.uuid().0));
}
