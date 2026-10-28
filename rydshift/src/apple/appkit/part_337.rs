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
    rydshift_tool::apple(structure = "AppKit.NSTextList.Options")
)]
pub struct NsTextListOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsTextListOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextListOptions {
    /// `AppKit.NSTextList.Options.prependEnclosingMarker`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "prependEnclosingMarker")
    )]
    pub fn prepend_enclosing_marker(platform: Platform) -> NsTextListOptions {
        platform.never()
    }
}

/// `AppKit.NSTextMovement`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSTextMovement"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTextMovement {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "return"))]
    Return,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tab"))]
    Tab,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "backtab"))]
    Backtab,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "right"))]
    Right,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "up"))]
    Up,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "down"))]
    Down,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cancel"))]
    Cancel,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "other"))]
    Other,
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

impl NsTextParagraph {
    /// `AppKit.NSTextParagraph.init(attributedString:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(attributedString:)"))]
    pub fn with_attributed_string(
        platform: Platform,
        attributed_string: Option<&NsAttributedString>,
    ) -> NsTextParagraph {
        let _ = attributed_string;
        platform.never()
    }

    /// `AppKit.NSTextParagraph.attributedString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedString"))]
    pub fn attributed_string(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// `AppKit.NSTextParagraph.paragraphContentRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paragraphContentRange"))]
    pub fn paragraph_content_range(&self) -> Option<NsTextRange> {
        match self.absent {}
    }

    /// `AppKit.NSTextParagraph.paragraphSeparatorRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paragraphSeparatorRange"))]
    pub fn paragraph_separator_range(&self) -> Option<NsTextRange> {
        match self.absent {}
    }

    /// `AppKit.NSTextParagraph.init(textContentManager:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textContentManager:)"))]
    pub fn with_text_content_manager(
        platform: Platform,
        text_content_manager: Option<&NsTextContentManager>,
    ) -> NsTextParagraph {
        let _ = text_content_manager;
        platform.never()
    }

    /// `AppKit.NSTextParagraph.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextParagraph {
        platform.never()
    }
}
