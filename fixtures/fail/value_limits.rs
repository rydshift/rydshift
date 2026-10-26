//@ backend: typescript
// A value the back end does not generate: a number beyond what JavaScript holds exactly.

pub fn big() -> usize {
    9_007_199_254_740_993
    //~^ ERROR rydshift: integer literal exceeds the exact range of a JavaScript number
}
