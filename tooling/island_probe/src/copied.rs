//! A value of a `Copy` type that stays in the island, as the compiler's copy and drop exports
//! hold one: each copy is a box of its own, which the host frees when nothing reaches it.

use super::{support, wire};

/// A number the host copies as `Copy` does.
#[derive(Clone, Copy)]
struct Mark {
    value: u32,
}

/// Makes a mark of the number it is handed, and gives its handle.
#[unsafe(no_mangle)]
pub extern "C" fn probe_mark() {
    support::answered(|input, output| -> Result<(), wire::Fault> {
        let mut input = wire::Input::new(input);
        let value: u32 = wire::Decode::decode(&mut input)?;
        input.finish()?;
        wire::Encode::encode(&wire::handle::give(Mark { value }), output)?;
        Ok(())
    });
}

/// Counts one more on the mark whose handle it is handed, and gives the count.
#[unsafe(no_mangle)]
pub extern "C" fn probe_bump_mark() {
    support::answered(|input, output| -> Result<(), wire::Fault> {
        let mut input = wire::Input::new(input);
        let held: wire::handle::Address = wire::Decode::decode(&mut input)?;
        input.finish()?;
        // SAFETY: the host hands back a handle `probe_mark` or `probe_copy_mark` gave, which
        // nothing else reaches during the call.
        let mark: &mut Mark = unsafe { wire::handle::borrow_mut(held) };
        mark.value = mark.value.wrapping_add(1);
        wire::Encode::encode(&mark.value, output)?;
        Ok(())
    });
}

/// Gives the number of a copy of the mark whose handle it is handed, which the host keeps.
#[unsafe(no_mangle)]
pub extern "C" fn probe_mark_value() {
    support::answered(|input, output| -> Result<(), wire::Fault> {
        let mut input = wire::Input::new(input);
        let held: wire::handle::Address = wire::Decode::decode(&mut input)?;
        input.finish()?;
        // SAFETY: the host hands a handle it keeps holding, which nothing changes during the
        // call.
        let mark: Mark = *unsafe { wire::handle::borrow(held) };
        wire::Encode::encode(&mark.value, output)?;
        Ok(())
    });
}

/// Copies the mark whose handle it is handed into a box of its own, as the compiler's copy
/// export does.
#[unsafe(no_mangle)]
pub extern "C" fn probe_copy_mark(address: usize) -> usize {
    support::guarded(|| {
        // SAFETY: the host hands a handle it keeps holding, which nothing changes during the
        // call.
        let mark: Mark = *unsafe { wire::handle::borrow(wire::handle::Address(address)) };
        wire::handle::give(mark).0
    })
}

/// Frees the mark whose handle it is handed, as the compiler's drop export does.
#[unsafe(no_mangle)]
pub extern "C" fn probe_release_mark(address: usize) {
    // SAFETY: the host lets go of a handle `probe_mark` or `probe_copy_mark` gave, and holds it
    // no more.
    support::guarded(|| unsafe { wire::handle::release::<Mark>(wire::handle::Address(address)) });
}
