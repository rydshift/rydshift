//! Covers: fixtures_dependent::deps.
//! A dependency's static read by a module of its own. The fixture's module is named for the
//! directory a build writes dependencies into, which tests that both are found; a module name
//! selects one module across every suite, so that name stays with the fixture.

use fixtures_dependency_base::GREETING;

pub fn main() {
    println!("deps {GREETING}");
}
