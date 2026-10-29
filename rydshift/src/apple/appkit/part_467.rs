// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextList {
    /// `AppKit.NSTextList.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextList {
        platform.never()
    }

    /// `AppKit.NSTextList.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSTextList.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `AppKit.NSTextListElement`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTextListElement"))]
pub struct NsTextListElement {
    pub(crate) absent: Absent,
}

impl Clone for NsTextListElement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextListElement {
    /// The value as a `AppKit.NSTextParagraph`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_text_paragraph(&self) -> NsTextParagraph {
        match self.absent {}
    }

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

    /// The value, where `object` is a `AppKit.NSTextListElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextListElement> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextListElement) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextListElement {
    /// `AppKit.NSTextListElement.init(children:textList:nestingLevel:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(children:textList:nestingLevel:)")
    )]
    pub fn with_children_text_list_nesting_level(
        platform: Platform,
        children: &[&NsTextListElement],
        text_list: &NsTextList,
        nesting_level: isize,
    ) -> Option<NsTextListElement> {
        let _ = (children, text_list, nesting_level);
        platform.never()
    }

    /// `AppKit.NSTextListElement.textList`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textList"))]
    pub fn text_list(&self) -> NsTextList {
        match self.absent {}
    }

    /// `AppKit.NSTextListElement.contents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contents"))]
    pub fn contents(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// `AppKit.NSTextListElement.attributedString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedString"))]
    pub fn attributed_string(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// `AppKit.NSTextListElement.childElements`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "childElements"))]
    pub fn child_elements(&self) -> Vec<NsTextListElement> {
        match self.absent {}
    }

    /// `AppKit.NSTextListElement.parent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parent"))]
    pub fn parent(&self) -> Option<NsTextListElement> {
        match self.absent {}
    }

    /// `AppKit.NSTextListElement.init(textContentManager:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textContentManager:)"))]
    pub fn with_text_content_manager(
        platform: Platform,
        text_content_manager: Option<&NsTextContentManager>,
    ) -> NsTextListElement {
        let _ = text_content_manager;
        platform.never()
    }

    /// `AppKit.NSTextListElement.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextListElement {
        platform.never()
    }
}

/// `AppKit.NSTextList.MarkerFormat`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSTextList.MarkerFormat")
)]
pub struct NsTextListMarkerFormat {
    pub(crate) absent: Absent,
}

impl Clone for NsTextListMarkerFormat {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextListMarkerFormat {
    /// `AppKit.NSTextList.MarkerFormat.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsTextListMarkerFormat {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSTextList.MarkerFormat.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsTextListMarkerFormat {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSTextList.MarkerFormat.box`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "box"))]
    pub fn box_(platform: Platform) -> NsTextListMarkerFormat {
        platform.never()
    }

    /// `AppKit.NSTextList.MarkerFormat.check`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "check"))]
    pub fn check(platform: Platform) -> NsTextListMarkerFormat {
        platform.never()
    }

    /// `AppKit.NSTextList.MarkerFormat.circle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "circle"))]
    pub fn circle(platform: Platform) -> NsTextListMarkerFormat {
        platform.never()
    }

    /// `AppKit.NSTextList.MarkerFormat.diamond`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "diamond"))]
    pub fn diamond(platform: Platform) -> NsTextListMarkerFormat {
        platform.never()
    }

    /// `AppKit.NSTextList.MarkerFormat.disc`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "disc"))]
    pub fn disc(platform: Platform) -> NsTextListMarkerFormat {
        platform.never()
    }

    /// `AppKit.NSTextList.MarkerFormat.hyphen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hyphen"))]
    pub fn hyphen(platform: Platform) -> NsTextListMarkerFormat {
        platform.never()
    }

    /// `AppKit.NSTextList.MarkerFormat.square`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "square"))]
    pub fn square(platform: Platform) -> NsTextListMarkerFormat {
        platform.never()
    }

    /// `AppKit.NSTextList.MarkerFormat.lowercaseHexadecimal`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "lowercaseHexadecimal")
    )]
    pub fn lowercase_hexadecimal(platform: Platform) -> NsTextListMarkerFormat {
        platform.never()
    }
}
