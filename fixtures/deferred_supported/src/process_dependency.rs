//! A supported standard operation reached directly and indirectly through a dependency is
//! retained and generated instead of becoming a deferred dependency failure.

use fixtures_dependency::{indirect_process_ids_agree, process_ids_agree};

pub fn main() {
    println!("{} {}", process_ids_agree(), indirect_process_ids_agree());
}
