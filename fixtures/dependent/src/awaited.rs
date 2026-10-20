//! An `async fn` of a dependency, awaited by an entry of this crate.

use fixtures_dependency_base::doubled;

pub async fn main() {
    println!("doubled {}", doubled(21).await);
}
