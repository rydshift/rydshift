//@ backend: typescript
// `array::from_fn` makes an array of the length its type names, which the TypeScript runtime is
// not handed yet.

pub fn squares() -> [usize; 3] {
    std::array::from_fn(|index| index * index) //~ ERROR rydshift: the TypeScript back end does not translate `array::from_fn`
}
