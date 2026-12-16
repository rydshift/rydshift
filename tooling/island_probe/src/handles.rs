//! A value the island keeps, which the host holds by a handle: made, changed, read, taken back
//! and let go of through the exports the compiler generates for it.

use crate::{support, wire};

/// A count the island keeps, which the host holds by a handle.
struct Tally {
    name: String,
    count: u32,
}

impl Drop for Tally {
    fn drop(&mut self) {
        println!("{} dropped at {}", self.name, self.count);
        // A brittle tally has no parts to share its count between, and dividing by none
        // panics.
        let parts = u32::from(self.name != "brittle");
        println!("{} each", self.count / parts);
    }
}

/// Makes a tally of the name it is handed, and gives its handle.
#[unsafe(no_mangle)]
pub extern "C" fn probe_tally() {
    support::answered(|input, output| -> Result<(), wire::Fault> {
        let mut input = wire::Input::new(input);
        let name: String = wire::Decode::decode(&mut input)?;
        input.finish()?;
        wire::Encode::encode(&wire::handle::give(Tally { name, count: 0 }), output)?;
        Ok(())
    });
}

/// Makes a tally for each name it is handed, and gives them back in a vector of room for one more,
/// each beside its place: the vector crosses as bytes, and each tally as the handle it is held by.
#[unsafe(no_mangle)]
pub extern "C" fn probe_tallies() {
    support::answered(|input, output| -> Result<(), wire::Fault> {
        let mut input = wire::Input::new(input);
        let names: Vec<String> = wire::Decode::decode(&mut input)?;
        input.finish()?;
        let mut tallies = Vec::with_capacity(names.len().saturating_add(1));
        for (place, name) in (0_u32..).zip(names) {
            tallies.push((place, Tally { name, count: place }));
        }
        wire::parts::give_vec(tallies, output, |(place, tally), output| {
            wire::Encode::encode(&place, output)?;
            wire::Encode::encode(&wire::handle::give(tally), output)
        })?;
        Ok(())
    });
}

/// Counts one more on the tally whose handle it is handed, and gives the count.
#[unsafe(no_mangle)]
pub extern "C" fn probe_count() {
    support::answered(|input, output| -> Result<(), wire::Fault> {
        let mut input = wire::Input::new(input);
        let held: wire::handle::Address = wire::Decode::decode(&mut input)?;
        input.finish()?;
        // SAFETY: the host hands back a handle `probe_tally` gave, which nothing else reaches
        // during the call.
        let tally: &mut Tally = unsafe { wire::handle::borrow_mut(held) };
        tally.count += 1;
        wire::Encode::encode(&tally.count, output)?;
        Ok(())
    });
}

/// Gives the name of the tally whose handle it is handed, and where the tally is.
#[unsafe(no_mangle)]
pub extern "C" fn probe_name() {
    support::answered(|input, output| -> Result<(), wire::Fault> {
        let mut input = wire::Input::new(input);
        let held: wire::handle::Address = wire::Decode::decode(&mut input)?;
        input.finish()?;
        // SAFETY: the host hands back a handle `probe_tally` gave, which nothing changes during
        // the call.
        let tally: &Tally = unsafe { wire::handle::borrow(held) };
        wire::Encode::encode(&tally.name, output)?;
        wire::Encode::encode(&wire::handle::show(tally), output)?;
        Ok(())
    });
}

/// Takes back the tally whose handle it is handed, and gives its count; the tally is dropped.
#[unsafe(no_mangle)]
pub extern "C" fn probe_finish() {
    support::answered(|input, output| -> Result<(), wire::Fault> {
        let mut input = wire::Input::new(input);
        let held: wire::handle::Address = wire::Decode::decode(&mut input)?;
        input.finish()?;
        // SAFETY: the host gives back a handle `probe_tally` gave, and holds it no more.
        let tally: Tally = unsafe { wire::handle::take(held) };
        wire::Encode::encode(&tally.count, output)?;
        Ok(())
    });
}

/// Drops the tally whose handle it is handed, as the compiler's drop export does.
#[unsafe(no_mangle)]
pub extern "C" fn probe_release_tally(address: usize) {
    // SAFETY: the host lets go of a handle `probe_tally` gave, and holds it no more.
    support::guarded(|| unsafe { wire::handle::release::<Tally>(wire::handle::Address(address)) });
}
