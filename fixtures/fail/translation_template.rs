//@ backend: typescript
// `formatting = "template"` writes plain `{}`s of `Display` alone: anything else is the
// runtime's to write.

#[cfg_attr(rydshift, rydshift_tool::translate(formatting = "template"))]
pub fn padded(value: u32) -> String {
    format!("[{value:>5}]")
    //~^ ERROR rydshift: `formatting = "template"` writes a plain `{}` alone: a width, a precision, a fill, an alignment, a sign, `0` or `#` is written by `formatting = "exact"`
}

#[cfg_attr(rydshift, rydshift_tool::translate(formatting = "template"))]
pub fn debugged(value: Option<u32>) -> String {
    format!("{value:?}")
    //~^ ERROR rydshift: `formatting = "template"` writes `{}` of `Display` alone: `{:?}` is written by `formatting = "exact"`
}
