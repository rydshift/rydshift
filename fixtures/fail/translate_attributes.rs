// `#[rydshift::translate(..)]` holds `decision = "strategy"` entries, each a decision there
// is and one of its strategies, each decision once.

#[rydshift::translate]
//~^ ERROR rydshift: a translate attribute is a list
pub fn bare(value: u8) -> u8 {
    value
}

#[rydshift::translate(integers)]
//~^ ERROR rydshift: a translate attribute holds `decision = "strategy"` entries
pub fn word(value: u8) -> u8 {
    value
}

#[rydshift::translate(numbers = "wrapping")]
//~^ ERROR rydshift: `numbers` is no translation decision: the decisions are `integers`, `bounds`, `f32`, `equality`, `fieldless`, `tag`, `formatting`, `naming`, `imports`, `runtime`, `panics` and `strings`
pub fn unknown_decision(value: u8) -> u8 {
    value
}

#[rydshift::translate(integers = "saturating")]
//~^ ERROR rydshift: `saturating` is no strategy of `integers`: its strategies are `wrapping`, `checked`, `bigint` and `number-unchecked`
pub fn unknown_strategy(value: u8) -> u8 {
    value
}

#[rydshift::translate(integers = "wrapping", integers = "checked")]
//~^ ERROR rydshift: `integers` is set twice
pub fn twice(value: u8) -> u8 {
    value
}

// How values are held is one decision for the whole program, which a scope cannot narrow.
#[rydshift::translate(integers = "bigint")]
//~^ ERROR rydshift: `integers = "bigint"` is the program's to decide, which every crate of it shares: it is set in `[translation]` alone
pub fn held(value: usize) -> usize {
    value
}

#[rydshift::translate(integers = "number-unchecked")]
//~^ ERROR rydshift: `integers = "number-unchecked"` is the program's to decide, which every crate of it shares: it is set in `[translation]` alone
pub fn numbers(value: u64) -> u64 {
    value
}
