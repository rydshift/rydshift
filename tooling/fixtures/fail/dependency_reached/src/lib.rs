// A crate that reaches items of its dependency that cannot be translated, one of them through a
// function nested in it: each item that uses one is rejected, and the dependency's own
// diagnostics say where.

pub fn pointers() -> u32 { //~ ERROR rydshift: `dependency_reached::pointers` uses `used::pointed`, which cannot be translated
    used::pointed()
}

pub fn indirect() -> u32 { //~ ERROR rydshift: `dependency_reached::indirect` uses `used::calls_pointed`, which cannot be translated
    used::calls_pointed()
}

pub fn nested() -> u32 { //~ ERROR rydshift: `dependency_reached::nested` uses `used::nests_pointed`, which cannot be translated
    used::nests_pointed()
}

pub fn fine() -> u32 {
    used::fine()
}
