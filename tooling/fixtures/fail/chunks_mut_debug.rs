// A slice's mutable chunks write the address of the slice they window as their `Debug`.

pub fn shown() -> String {
    let mut values = [1, 2, 3];
    format!("{:?}", values.chunks_mut(2))
    //~^ ERROR rydshift: the standard library's `Debug` of a slice's mutable chunks writes the address of the slice, which no value of the translated program has
}
