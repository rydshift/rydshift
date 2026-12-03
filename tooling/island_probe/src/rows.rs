//! A row of values that stay in the island: the host holds the row by its handle and is lent its
//! elements where they are, to read and to change in place.

use super::{support, wire};

/// A name and how many times it was counted.
struct Count {
    name: String,
    count: u32,
}

/// Makes a row of a count for each name it is handed, and gives the row's handle and where its
/// elements are.
#[unsafe(no_mangle)]
pub extern "C" fn probe_counts() {
    support::answered(|input, output| -> Result<(), wire::Fault> {
        let mut input = wire::Input::new(input);
        let names: Vec<String> = wire::Decode::decode(&mut input)?;
        input.finish()?;
        let row: Vec<Count> = names
            .into_iter()
            .map(|name| Count { name, count: 0 })
            .collect();
        let held = wire::handle::give(row);
        // SAFETY: `held` was given for a row just now, which nothing changes while it is lent.
        let row: &Vec<Count> = unsafe { wire::handle::borrow(held) };
        wire::Encode::encode(&held, output)?;
        wire::Encode::encode(&wire::handle::show_elements(row), output)?;
        Ok(())
    });
}

/// Counts one more on each count of the slice it is lent, in place, and gives the total.
#[unsafe(no_mangle)]
pub extern "C" fn probe_count_each() {
    support::answered(|input, output| -> Result<(), wire::Fault> {
        let mut input = wire::Input::new(input);
        let lent: wire::handle::Elements = wire::Decode::decode(&mut input)?;
        input.finish()?;
        // SAFETY: the host lends a slice `probe_counts` showed, which only this borrow reaches
        // during the call.
        let counts: &mut [Count] = unsafe { wire::handle::borrow_elements_mut(lent) };
        let mut total = 0_u32;
        for each in counts {
            each.count += 1;
            total += each.count;
        }
        wire::Encode::encode(&total, output)?;
        Ok(())
    });
}

/// Gives each name and count of the slice it is lent, and where the slice's last element is.
#[unsafe(no_mangle)]
pub extern "C" fn probe_read_counts() {
    support::answered(|input, output| -> Result<(), wire::Fault> {
        let mut input = wire::Input::new(input);
        let lent: wire::handle::Elements = wire::Decode::decode(&mut input)?;
        input.finish()?;
        // SAFETY: the host lends a slice `probe_counts` showed, which nothing changes during
        // the call.
        let counts: &[Count] = unsafe { wire::handle::borrow_elements(lent) };
        let read: Vec<String> = counts
            .iter()
            .map(|each| format!("{} {}", each.name, each.count))
            .collect();
        wire::Encode::encode(&read, output)?;
        wire::Encode::encode(
            &wire::handle::show_elements(counts.get(1..).unwrap_or_default()),
            output,
        )?;
        Ok(())
    });
}

/// Drops the row whose handle it is handed, as the compiler's drop export does.
#[unsafe(no_mangle)]
pub extern "C" fn probe_release_counts(address: usize) {
    // SAFETY: the host lets go of a handle `probe_counts` gave, and holds it no more.
    support::guarded(|| unsafe {
        wire::handle::release::<Vec<Count>>(wire::handle::Address(address));
    });
}
