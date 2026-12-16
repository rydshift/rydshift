//! A cell whose value is in another crate's island, which the program lends this one while it is
//! there. Every crate's island is in the program's address space, so this island reaches the cell
//! where the other keeps it: the program asks the other where that is (`Act::Where`), and writes
//! the cell here as its address and the values it is the first cell of. Nothing of it is this
//! island's to send home: its entry is let go of as the call that lent it ends.

use crate::__rydshift_extern_core::{any::TypeId, mem, ptr};
use crate::__rydshift_extern_std::convert::TryFrom;
use crate::__rydshift_extern_std::vec::Vec;

use super::acts::Celled;
use super::{Decode, Encode, Entry, Input, Malformed, TooLong, type_of, with_cells, with_local};

/// The bits of a type's identity, which are the same in every crate's island of one program.
pub(super) fn identity(kind: TypeId) -> u128 {
    // SAFETY: a `TypeId` is sixteen bytes of no padding, which the transmute checks the size of;
    // its bits are compared and never made a `TypeId` again.
    unsafe { mem::transmute::<TypeId, u128>(kind) }
}

/// Answers where cell `number` is, and the values it is the first cell of: the address 0 where it
/// is not where it stays yet.
pub(super) fn answer_where(number: u64, output: &mut Vec<u8>) -> Result<(), TooLong> {
    let (at, holders) = with_cells(|cells| {
        let Some(entry) = cells.entries.get(&number) else {
            return (0_u64, Vec::new());
        };
        let at = entry.at.map_or(0, |at| u64::try_from(at).unwrap_or(0));
        let holders: Vec<(u128, u64)> = entry
            .holders
            .iter()
            .map(|(kind, at)| (identity(*kind), u64::try_from(*at).unwrap_or(0)))
            .collect();
        (at, holders)
    });
    at.encode(output)?;
    u32::try_from(holders.len())
        .map_err(|_| TooLong(holders.len()))?
        .encode(output)?;
    for (kind, at) in holders {
        kind.encode(output)?;
        at.encode(output)?;
    }
    Ok(())
}

/// Reads the cell numbered `number` here, which another crate's island has at the address that
/// follows: as its bits, which stand for it where the value it is in is read as it is, and an
/// entry the lend finds it by.
pub(super) fn read_foreign<Kind: Celled>(
    input: &mut Input<'_>,
    number: u64,
) -> Result<Kind, Malformed> {
    let at = usize::try_from(u64::decode(input)?).map_err(|_| Malformed::Cell)?;
    if at == 0 {
        return Err(Malformed::Cell);
    }
    let count = u32::decode(input)?;
    let mut holders = Vec::new();
    for _ in 0..count {
        let kind = u128::decode(input)?;
        let held_at = usize::try_from(u64::decode(input)?).map_err(|_| Malformed::Cell)?;
        holders.push((kind, held_at));
    }
    with_cells(|cells| {
        let mut entry = Entry::of::<Kind>(Some(at));
        entry.holders.push((type_of::<Kind>(), at));
        entry.foreign = Some(holders);
        cells.entries.insert(number, entry);
    });
    with_local(|local| local.read.push(number));
    // SAFETY: the other island keeps the cell there, of this type, for as long as the call that
    // lent it here runs.
    Ok(unsafe { ptr::read(ptr::with_exposed_provenance::<Kind>(at)) })
}
