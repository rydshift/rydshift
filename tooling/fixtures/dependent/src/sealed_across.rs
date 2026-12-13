//! Impls of a dependency's traits whose supertrait is private to it: the record of each impl used
//! here holds that of its supertrait, which nothing else of the program names.

use fixtures_dependency_base::sealed::{Finds, Reach, Shown, found, shown};

#[expect(
    clippy::needless_borrows_for_generic_args,
    reason = "a borrow is what is handed on"
)]
pub fn main() {
    let reach = Reach { start: 1, end: 4 };
    println!("{} {}", found("sealed", reach), found("sealed", &reach));
    println!("{:?}", (&Reach { start: 4, end: 9 }).find("sealed"));
    println!("{} {}", shown(&"text"), shown(&vec![1_u8, 2, 3]));
    println!("{}", (&7_i32).shown());
}
