// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.AttributeScopes.UIKitAttributes`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.AttributeScopes.UIKitAttributes")
)]
pub struct AttributeScopesUiKitAttributes {
    pub(crate) absent: Absent,
}

impl Clone for AttributeScopesUiKitAttributes {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AttributeScopesUiKitAttributes {
    /// `UIKit.AttributeScopes.UIKitAttributes.foundation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "foundation", module = "UIKit")
    )]
    pub fn foundation(&self) -> AttributeScopesFoundationAttributes {
        match self.absent {}
    }
}

/// `UIKit.NSAdaptiveImageGlyph`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSAdaptiveImageGlyph"))]
pub struct NsAdaptiveImageGlyph {
    pub(crate) absent: Absent,
}

impl Clone for NsAdaptiveImageGlyph {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAdaptiveImageGlyph {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSAdaptiveImageGlyph`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsAdaptiveImageGlyph> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsAdaptiveImageGlyph) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsAdaptiveImageGlyph {
    /// `UIKit.NSAdaptiveImageGlyph.init(imageContent:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(imageContent:)"))]
    pub fn with_image_content(platform: Platform, image_content: &[u8]) -> NsAdaptiveImageGlyph {
        let _ = image_content;
        platform.never()
    }

    /// `UIKit.NSAdaptiveImageGlyph.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> NsAdaptiveImageGlyph {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.NSAdaptiveImageGlyph.imageContent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageContent"))]
    pub fn image_content(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `UIKit.NSAdaptiveImageGlyph.contentIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentIdentifier"))]
    pub fn content_identifier(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.NSAdaptiveImageGlyph.contentDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentDescription"))]
    pub fn content_description(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.NSAdaptiveImageGlyph.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsAdaptiveImageGlyph {
        platform.never()
    }

    /// `UIKit.NSAdaptiveImageGlyph.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.NSAdaptiveImageGlyph.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSAttributedString.DocumentAttributeKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSAttributedString.DocumentAttributeKey")
)]
pub struct NsAttributedStringDocumentAttributeKey {
    pub(crate) absent: Absent,
}

impl Clone for NsAttributedStringDocumentAttributeKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAttributedStringDocumentAttributeKey {
    /// `UIKit.NSAttributedString.DocumentAttributeKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", module = "UIKit"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsAttributedStringDocumentAttributeKey {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentAttributeKey.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", module = "UIKit")
    )]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsAttributedStringDocumentAttributeKey {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentAttributeKey.documentType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "documentType", module = "UIKit")
    )]
    pub fn document_type(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentAttributeKey.characterEncoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "characterEncoding", module = "UIKit")
    )]
    pub fn character_encoding(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentAttributeKey.defaultAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultAttributes", module = "UIKit")
    )]
    pub fn default_attributes(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentAttributeKey.paperSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "paperSize", module = "UIKit")
    )]
    pub fn paper_size(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentAttributeKey.viewSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "viewSize", module = "UIKit")
    )]
    pub fn view_size(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentAttributeKey.viewZoom`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "viewZoom", module = "UIKit")
    )]
    pub fn view_zoom(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentAttributeKey.viewMode`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "viewMode", module = "UIKit")
    )]
    pub fn view_mode(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentAttributeKey.defaultFontExcluded`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultFontExcluded", module = "UIKit")
    )]
    pub fn default_font_excluded(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }
}
