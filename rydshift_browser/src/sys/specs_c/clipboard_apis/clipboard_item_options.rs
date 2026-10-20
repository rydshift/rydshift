// What `clipboard-apis` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `ClipboardItemOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ClipboardItemOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "presentationStyle"))]
    pub presentation_style: Option<PresentationStyle>,
}

/// The enumeration `PresentationStyle`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PresentationStyle {
    #[cfg_attr(rydshift, rydshift::host(value = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift::host(value = "inline"))]
    Inline,
    #[cfg_attr(rydshift, rydshift::host(value = "attachment"))]
    Attachment,
}

/// The dictionary `ClipboardUnsanitizedFormats`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ClipboardUnsanitizedFormats {
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift::host(member = "unsanitized"))]
    pub unsanitized: Option<Vec<String>>,
}
