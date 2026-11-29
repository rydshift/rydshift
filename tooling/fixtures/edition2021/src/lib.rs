//! Parity fixtures for a crate of edition 2021, whose temporaries live longer than 2024's: those
//! of a block's tail expression outlive the block's locals, and those of an `if let` scrutinee
//! outlive its `else`.

pub mod edition_tail_temporaries;
