// Values the back end does not generate: a function of a trait or of the standard library
// taken as a value, and a number beyond what JavaScript holds exactly.

pub fn converted(words: Vec<&str>) -> Vec<String> {
    words.into_iter().map(Into::into).collect()
    //~^ ERROR rydshift: this trait function value is not generated
}

pub fn lengths(lists: Vec<Vec<u8>>) -> Vec<usize> {
    lists.iter().map(Vec::len).collect()
    //~^ ERROR rydshift: this standard function value is not generated
}

pub fn big() -> usize {
    9_007_199_254_740_993
    //~^ ERROR rydshift: integer literal exceeds the exact range of a JavaScript number
}
