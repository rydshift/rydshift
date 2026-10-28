// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextListMarkerFormat {
    /// `AppKit.NSTextList.MarkerFormat.uppercaseHexadecimal`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "uppercaseHexadecimal")
    )]
    pub fn uppercase_hexadecimal(platform: Platform) -> NsTextListMarkerFormat {
        platform.never()
    }

    /// `AppKit.NSTextList.MarkerFormat.octal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "octal"))]
    pub fn octal(platform: Platform) -> NsTextListMarkerFormat {
        platform.never()
    }

    /// `AppKit.NSTextList.MarkerFormat.lowercaseAlpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lowercaseAlpha"))]
    pub fn lowercase_alpha(platform: Platform) -> NsTextListMarkerFormat {
        platform.never()
    }

    /// `AppKit.NSTextList.MarkerFormat.uppercaseAlpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "uppercaseAlpha"))]
    pub fn uppercase_alpha(platform: Platform) -> NsTextListMarkerFormat {
        platform.never()
    }

    /// `AppKit.NSTextList.MarkerFormat.lowercaseLatin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lowercaseLatin"))]
    pub fn lowercase_latin(platform: Platform) -> NsTextListMarkerFormat {
        platform.never()
    }

    /// `AppKit.NSTextList.MarkerFormat.uppercaseLatin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "uppercaseLatin"))]
    pub fn uppercase_latin(platform: Platform) -> NsTextListMarkerFormat {
        platform.never()
    }

    /// `AppKit.NSTextList.MarkerFormat.lowercaseRoman`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lowercaseRoman"))]
    pub fn lowercase_roman(platform: Platform) -> NsTextListMarkerFormat {
        platform.never()
    }

    /// `AppKit.NSTextList.MarkerFormat.uppercaseRoman`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "uppercaseRoman"))]
    pub fn uppercase_roman(platform: Platform) -> NsTextListMarkerFormat {
        platform.never()
    }

    /// `AppKit.NSTextList.MarkerFormat.decimal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "decimal"))]
    pub fn decimal(platform: Platform) -> NsTextListMarkerFormat {
        platform.never()
    }
}

/// `AppKit.NSTextList.Options`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTextList.Options", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextListOptions(pub usize);

impl std::ops::BitOr for NsTextListOptions {
    type Output = NsTextListOptions;

    fn bitor(self, other: NsTextListOptions) -> NsTextListOptions {
        NsTextListOptions(self.0 | other.0)
    }
}

impl NsTextListOptions {
    /// `AppKit.NSTextList.Options.prependEnclosingMarker`.
    pub const PREPEND_ENCLOSING_MARKER: NsTextListOptions = NsTextListOptions(1);
}

/// `any AppKit.NSTextLocation`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSTextLocation"))]
pub struct AnyNsTextLocation {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextLocation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextLocation {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextLocation) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSTextMovement`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSTextMovement"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextMovement(pub isize);

impl NsTextMovement {
    /// `AppKit.NSTextMovement.return`.
    pub const RETURN: NsTextMovement = NsTextMovement(16);

    /// `AppKit.NSTextMovement.tab`.
    pub const TAB: NsTextMovement = NsTextMovement(17);

    /// `AppKit.NSTextMovement.backtab`.
    pub const BACKTAB: NsTextMovement = NsTextMovement(18);

    /// `AppKit.NSTextMovement.left`.
    pub const LEFT: NsTextMovement = NsTextMovement(19);

    /// `AppKit.NSTextMovement.right`.
    pub const RIGHT: NsTextMovement = NsTextMovement(20);

    /// `AppKit.NSTextMovement.up`.
    pub const UP: NsTextMovement = NsTextMovement(21);

    /// `AppKit.NSTextMovement.down`.
    pub const DOWN: NsTextMovement = NsTextMovement(22);

    /// `AppKit.NSTextMovement.cancel`.
    pub const CANCEL: NsTextMovement = NsTextMovement(23);

    /// `AppKit.NSTextMovement.other`.
    pub const OTHER: NsTextMovement = NsTextMovement(0);
}

/// `AppKit.NSTextParagraph`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTextParagraph"))]
pub struct NsTextParagraph {
    pub(crate) absent: Absent,
}

impl Clone for NsTextParagraph {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextParagraph {
    /// The value as a `AppKit.NSTextElement`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_text_element(&self) -> NsTextElement {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextParagraph`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextParagraph> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextParagraph) -> bool {
        let _ = other;
        match self.absent {}
    }
}
