//! Covers: fixtures_islands_released::island_reexported_generics.
//! Generic functions and trait methods only an island runs, of a module another crate re-exports
//! whole: the crate that names them through the re-export instantiates them in its own island, and
//! none of them is translated.

use fixtures_islands_reexporting_module::converting::__private::{Convert, kind_of};
use fixtures_islands_reexporting_module::converting::Field;

pub fn main() {
    let narrow = Field::new(7_u16);
    let wide = Field::new(40_u64);
    println!(
        "{} {} {} {}",
        (&narrow).kind(),
        (&narrow).write(5),
        (&narrow).read(),
        kind_of(&narrow)
    );
    println!("{} {} {}", (&wide).kind(), (&wide).write(2), kind_of(&wide));
}
