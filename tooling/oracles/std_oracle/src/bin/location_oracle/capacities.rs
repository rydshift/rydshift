//! Where the standard library's collections overflow what they can hold, and where a sort meets
//! an order no comparison gives.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::io;

/// Where a request for more room than `usize` holds overflows its capacity, and where a sort
/// meets answers no order gives.
pub(super) fn record_capacities() -> io::Result<()> {
    super::record(
        "capacityOverflow",
        super::caught_location(|| {
            let _vector = Vec::<u8>::with_capacity(usize::MAX);
        }),
    )?;
    super::record(
        "sliceRepeatCapacityOverflow",
        super::caught_location(|| {
            let _repeated = b"0123456789abcdef".repeat(usize::MAX);
        }),
    )?;
    super::record(
        "hashTableCapacityOverflow",
        super::caught_location(|| {
            let _map = HashMap::<u8, u8>::with_capacity(usize::MAX);
        }),
    )?;
    super::record(
        "sortOrderViolation",
        super::caught_location(|| {
            // Answers that no order gives, which the merge of Rust's small sort detects.
            let mut values: Vec<u64> = (0..32_u64)
                .map(|index| index.wrapping_mul(2_654_435_761) % 97)
                .collect();
            let mut state = 0_u64;
            values.sort_by(|_, _| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                if state >> 63 == 0 {
                    Ordering::Less
                } else {
                    Ordering::Greater
                }
            });
        }),
    )?;
    Ok(())
}
