pub fn bump_rest(held: &mut [i32; 4]) -> usize {
    let [first, rest @ ..] = held;
    //~^ ERROR rydshift: the rest of an array pattern bound by mutable reference is not supported
    *first += 1;
    rest[0] += 10;
    rest.len()
}
