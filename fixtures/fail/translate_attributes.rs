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
//~^ ERROR rydshift: `numbers` is no translation decision: the decisions are `integers`
pub fn unknown_decision(value: u8) -> u8 {
    value
}

#[rydshift::translate(integers = "saturating")]
//~^ ERROR rydshift: `saturating` is no strategy of `integers`: its strategies are `wrapping` and `checked`
pub fn unknown_strategy(value: u8) -> u8 {
    value
}

#[rydshift::translate(integers = "wrapping", integers = "checked")]
//~^ ERROR rydshift: `integers` is set twice
pub fn twice(value: u8) -> u8 {
    value
}
