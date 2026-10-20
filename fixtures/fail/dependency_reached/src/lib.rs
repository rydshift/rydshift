// A crate that reaches items of its dependency that cannot be translated: each item that uses
// one is rejected, and the dependency's own diagnostics say where.

pub fn threads() -> u32 { //~ ERROR rydshift: `dependency_reached::threads` uses `used::spawned`, which cannot be translated
    used::spawned()
}

pub fn indirect() -> u32 { //~ ERROR rydshift: `dependency_reached::indirect` uses `used::calls_spawned`, which cannot be translated
    used::calls_spawned()
}

pub fn fine() -> u32 {
    used::fine()
}
