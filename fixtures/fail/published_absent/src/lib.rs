// A crate built against a published translation of its dependency that does not have an item the
// crate reaches. The item has a need, which this build sets aside for its island and the build
// that published the package could not, so only the registry's entry says it is missing; and the
// dependency is built here with other settings than it was published with, so its crate has
// another key.

pub fn first() -> u8 { //~ ERROR rydshift: `published_absent::first` uses `fixtures_dependency_base::first_byte`, which cannot be translated
    fixtures_dependency_base::first_byte(&[7])
}

pub fn greeting() -> &'static str {
    fixtures_dependency_base::GREETING
}
