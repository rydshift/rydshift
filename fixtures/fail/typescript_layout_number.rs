//@ backend: typescript
// Generic code is handed the layout of what it sorts, its size a JavaScript number: a type whose
// size a number does not count exactly cannot be handed.

fn sorted<T: Ord>(values: &mut [T]) {
    values.sort();
}

pub fn huge(values: &mut [[u8; 1 << 54]]) {
    sorted(values); //~ ERROR rydshift: a type larger than a JavaScript number counts exactly, whose layout generic code is handed
}
