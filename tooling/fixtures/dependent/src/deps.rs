//! A module named for the directory a build writes its dependencies into: it is written beside
//! that directory under another name, and both are found.

use fixtures_dependency_base::GREETING;

pub fn main() {
    println!("deps {GREETING}");
}
