//@ backend: typescript
// `#[rydshift_tool::translate(..)]` holds `decision = "strategy"` entries, each a decision there
// is and one of its strategies, each decision once.

#[rydshift_tool::translate]
//~^ ERROR rydshift: a translate attribute is a list
pub fn bare(value: u8) -> u8 {
    value
}

#[rydshift_tool::translate(integers)]
//~^ ERROR rydshift: a translate attribute holds `decision = "strategy"` entries
pub fn word(value: u8) -> u8 {
    value
}

#[rydshift_tool::translate(numbers = "wrapping")]
//~^ ERROR rydshift: `numbers` is no translation decision: the decisions are `integers`, `bounds`, `panics`, `holding`, `strings`, `imports`, `runtime`, `f32` and `formatting`
pub fn unknown_decision(value: u8) -> u8 {
    value
}

#[rydshift_tool::translate(integers = "saturating")]
//~^ ERROR rydshift: `saturating` is no strategy of `integers`: its strategies are `wrapping`, `checked` and `unchecked`
pub fn unknown_strategy(value: u8) -> u8 {
    value
}

#[rydshift_tool::translate(integers = "wrapping", integers = "checked")]
//~^ ERROR rydshift: `integers` is set twice
pub fn twice(value: u8) -> u8 {
    value
}

// How values are held is one decision for the whole program, which a scope cannot narrow.
#[rydshift_tool::translate(holding = "bigint")]
//~^ ERROR rydshift: `holding = "bigint"` is the program's to decide, which every crate of it shares: it is set in `[translation]` alone
pub fn held(value: usize) -> usize {
    value
}

#[rydshift_tool::translate(panics = "abort")]
//~^ ERROR rydshift: `panics = "abort"` is the program's to decide, which every crate of it shares: it is set in `[translation]` alone
pub fn aborts(value: u64) -> u64 {
    value
}
