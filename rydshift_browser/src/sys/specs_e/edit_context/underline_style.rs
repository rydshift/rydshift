// What `edit-context` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `UnderlineStyle`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UnderlineStyle {
    #[cfg_attr(rydshift, rydshift::host(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift::host(value = "solid"))]
    Solid,
    #[cfg_attr(rydshift, rydshift::host(value = "dotted"))]
    Dotted,
    #[cfg_attr(rydshift, rydshift::host(value = "dashed"))]
    Dashed,
    #[cfg_attr(rydshift, rydshift::host(value = "wavy"))]
    Wavy,
}

/// The enumeration `UnderlineThickness`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UnderlineThickness {
    #[cfg_attr(rydshift, rydshift::host(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift::host(value = "thin"))]
    Thin,
    #[cfg_attr(rydshift, rydshift::host(value = "thick"))]
    Thick,
}

/// The dictionary `TextFormatUpdateEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct TextFormatUpdateEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "textFormats"))]
    pub text_formats: Option<Vec<TextFormat>>,
}

/// The dictionary `CharacterBoundsUpdateEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct CharacterBoundsUpdateEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "rangeStart"))]
    pub range_start: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "rangeEnd"))]
    pub range_end: Option<u32>,
}
