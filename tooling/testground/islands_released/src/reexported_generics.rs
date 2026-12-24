//! Covers: fixtures_islands_released::island_reexported_generics,
//! fixtures_islands_dependency::converting.
//! Generic functions and trait methods only an island runs, of a module another crate re-exports
//! whole: the crate that names them through the re-export instantiates them in its own island, and
//! none of them is translated. A field of a measured value converts by the impl of `Field`, which
//! the call through `&Field` finds first, and a kind is described by a closure handed over.

use fixtures_islands_reexporting_module::converting::__private::{Convert, described, kind_of};
use fixtures_islands_reexporting_module::converting::Field;

#[expect(
    clippy::needless_borrow,
    reason = "the case calls through `&Field`, whose impl the call finds first"
)]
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
    println!(
        "{} {} {} {}",
        (&wide).kind(),
        (&wide).write(2),
        (&wide).read(),
        kind_of(&wide)
    );
    println!(
        "{} {}",
        described::<Field<u16>>(|| (&narrow).kind()),
        described::<u64>(|| kind_of(&wide))
    );
}
