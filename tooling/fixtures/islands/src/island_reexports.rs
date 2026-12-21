//! What a module re-exports of crates with island functions: one by name, which is called through
//! the island at this path as at its own, with the type it takes, and each crate whole, whose
//! generic functions are among what it holds: one run at a type whose sampler is translated, and
//! at one whose sampler only the island runs; one through an associated type generic over a
//! constant of its own; one through associated types that bound each other in a cycle; and a
//! generic type of the crate's that calls a provided method only the island runs.

mod declared {
    use super::{Parcel, checksum, kept, update};

    /// Through the sampler of `u64`, which only the island runs.
    fn sampled_aside(source: &mut kept::Counting) -> u64 {
        kept::sampled(source)
    }

    /// Through the turns of `Biased`, which only the island takes.
    fn turns_aside() -> Vec<(u32, u8)> {
        kept::turns::<kept::Biased>(7)
    }

    pub fn main() {
        println!("{}", checksum(b"crossed"));
        let parcel = update(Parcel {
            count: 4,
            label: String::from("held"),
        });
        println!("{} {}", parcel.count, parcel.label);
        println!("{}", kept::summed(&[1_u8, 2, 3]));
        println!("{}", kept::tally(5));
        println!("{}", kept::tally(6));
        let mut source = kept::Counting(6);
        let direct: u32 = kept::sampled(&mut source);
        println!("{direct} {} {}", sampled_aside(&mut source), source.0);
        println!("{:?}", kept::turns::<kept::Fair>(5));
        println!("{:?}", turns_aside());
        println!("{:?} {:?}", kept::around::<u16>(), kept::around::<i32>());
        println!(
            "{} {}",
            kept::Lister::new(kept::Compact).list(&[1, 22]),
            kept::Lister::new(kept::Loud).list(&[3])
        );
        println!("{}", kept::adding(2)(3));
    }
}

pub use declared::main;
pub use fixtures_islands_dependency as kept;
pub use fixtures_islands_dependency::{Parcel, checksum, update};
pub use fixtures_islands_handle_dependency as handled;
