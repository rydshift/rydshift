//! What the native oracles share: the generator their cases are drawn from, and how they write
//! what a case did.

use std::any::Any;

/// `xorshift32`, which the replay does not need: it reads the keys the cases print.
pub struct Generator(pub u32);

impl Generator {
    pub fn draw(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
}

pub fn joined(values: &[u32]) -> String {
    values
        .iter()
        .map(u32::to_string)
        .collect::<Vec<String>>()
        .join(",")
}

/// The values, or past 300 of them, a hash of them.
pub fn summary(values: &[u32]) -> String {
    if values.len() <= 300 {
        return joined(values);
    }
    let hash = values.iter().fold(0x811c_9dc5_u32, |hash, value| {
        (hash ^ value).wrapping_mul(0x0100_0193)
    });
    format!("#{hash}")
}

/// The message a panic was raised with.
pub fn message(payload: &(dyn Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|text| (*text).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_default()
}
