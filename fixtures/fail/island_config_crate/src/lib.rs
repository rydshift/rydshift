//! A path in `[island]` names a crate of the package: its library or one of its binaries.
//~? ERROR rydshift: `[island]` sets `elsewhere::decode` aside, and the package `island_config_crate` has no crate `elsewhere`

pub fn decode(byte: u8) -> u32 {
    u32::from(byte)
}
