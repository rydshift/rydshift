//! A value whose size only a pointer to it knows, held by its address and its length, as the
//! compiler's exports hold one: given in its box, lent where it is, and dropped by both words.

use super::{support, wire};

/// Text the island keeps, which ends in its bytes.
#[repr(transparent)]
struct Spelled([u8]);

impl Spelled {
    fn boxed(text: &str) -> Box<Spelled> {
        let bytes: Box<[u8]> = text.as_bytes().into();
        // SAFETY: `Spelled` is `repr(transparent)` over the slice, so the box of one is the box
        // of the other with the same length.
        unsafe { Box::from_raw(Box::into_raw(bytes) as *mut Spelled) }
    }
}

impl Drop for Spelled {
    fn drop(&mut self) {
        println!("spelled {} dropped", self.0.len());
    }
}

/// Spells the text it is handed, and gives its handle.
#[unsafe(no_mangle)]
pub extern "C" fn probe_spell() {
    support::answered(|input, output| -> Result<(), wire::Fault> {
        let mut input = wire::Input::new(input);
        let text: String = wire::Decode::decode(&mut input)?;
        input.finish()?;
        wire::Encode::encode(&wire::handle::give_boxed(Spelled::boxed(&text)), output)?;
        Ok(())
    });
}

/// Gives the text of the spelling whose handle it is handed, and shows its last byte on.
#[unsafe(no_mangle)]
pub extern "C" fn probe_spelled() {
    support::answered(|input, output| -> Result<(), wire::Fault> {
        let mut input = wire::Input::new(input);
        let held: wire::handle::Placed<Spelled> = wire::Decode::decode(&mut input)?;
        input.finish()?;
        // SAFETY: the host hands back a handle `probe_spell` gave, which nothing changes during
        // the call.
        let spelled: &Spelled = unsafe { wire::handle::borrow_placed(held) };
        wire::Encode::encode(&String::from_utf8_lossy(&spelled.0).into_owned(), output)?;
        Ok(())
    });
}

/// Drops the spelling whose handle it is handed, as the compiler's drop export does.
#[unsafe(no_mangle)]
pub extern "C" fn probe_release_spelled(address: usize, extent: usize) {
    // SAFETY: the host lets go of a handle `probe_spell` gave, and holds it no more.
    support::guarded(|| unsafe {
        wire::handle::release_placed::<Spelled>(wire::handle::Placed::of_words(address, extent))
    });
}
