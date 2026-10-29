// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsParagraphStyle {
    /// `UIKit.NSParagraphStyle.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsParagraphStyle> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.NSParagraphStyle.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> NsTextAlignment {
        match self.absent {}
    }

    /// `UIKit.NSParagraphStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsParagraphStyle {
        platform.never()
    }

    /// `UIKit.NSParagraphStyle.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.NSParagraphStyle.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.NSParagraphStyle.LineBreakStrategy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.NSParagraphStyle.LineBreakStrategy", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsParagraphStyleLineBreakStrategy(pub usize);

impl std::ops::BitOr for NsParagraphStyleLineBreakStrategy {
    type Output = NsParagraphStyleLineBreakStrategy;

    fn bitor(self, other: NsParagraphStyleLineBreakStrategy) -> NsParagraphStyleLineBreakStrategy {
        NsParagraphStyleLineBreakStrategy(self.0 | other.0)
    }
}

impl NsParagraphStyleLineBreakStrategy {
    /// `UIKit.NSParagraphStyle.LineBreakStrategy.pushOut`.
    pub const PUSH_OUT: NsParagraphStyleLineBreakStrategy = NsParagraphStyleLineBreakStrategy(1);

    /// `UIKit.NSParagraphStyle.LineBreakStrategy.hangulWordPriority`.
    pub const HANGUL_WORD_PRIORITY: NsParagraphStyleLineBreakStrategy =
        NsParagraphStyleLineBreakStrategy(2);

    /// `UIKit.NSParagraphStyle.LineBreakStrategy.standard`.
    pub const STANDARD: NsParagraphStyleLineBreakStrategy =
        NsParagraphStyleLineBreakStrategy(65535);
}

/// `UIKit.NSRectAlignment`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.NSRectAlignment"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsRectAlignment(pub isize);

impl NsRectAlignment {
    /// `UIKit.NSRectAlignment.none`.
    pub const NONE: NsRectAlignment = NsRectAlignment(0);

    /// `UIKit.NSRectAlignment.top`.
    pub const TOP: NsRectAlignment = NsRectAlignment(1);

    /// `UIKit.NSRectAlignment.topLeading`.
    pub const TOP_LEADING: NsRectAlignment = NsRectAlignment(2);

    /// `UIKit.NSRectAlignment.leading`.
    pub const LEADING: NsRectAlignment = NsRectAlignment(3);

    /// `UIKit.NSRectAlignment.bottomLeading`.
    pub const BOTTOM_LEADING: NsRectAlignment = NsRectAlignment(4);

    /// `UIKit.NSRectAlignment.bottom`.
    pub const BOTTOM: NsRectAlignment = NsRectAlignment(5);

    /// `UIKit.NSRectAlignment.bottomTrailing`.
    pub const BOTTOM_TRAILING: NsRectAlignment = NsRectAlignment(6);

    /// `UIKit.NSRectAlignment.trailing`.
    pub const TRAILING: NsRectAlignment = NsRectAlignment(7);

    /// `UIKit.NSRectAlignment.topTrailing`.
    pub const TOP_TRAILING: NsRectAlignment = NsRectAlignment(8);
}

/// `UIKit.NSShadow`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSShadow"))]
pub struct NsShadow {
    pub(crate) absent: Absent,
}

impl Clone for NsShadow {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsShadow {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSShadow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsShadow> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsShadow) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsShadow {
    /// `UIKit.NSShadow.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsShadow {
        platform.never()
    }

    /// `UIKit.NSShadow.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsShadow> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.NSShadow.shadowOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowOffset"))]
    pub fn shadow_offset(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `UIKit.NSShadow.shadowOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowOffset", set))]
    pub fn set_shadow_offset(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSShadow.shadowBlurRadius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowBlurRadius"))]
    pub fn shadow_blur_radius(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.NSShadow.shadowBlurRadius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowBlurRadius", set))]
    pub fn set_shadow_blur_radius(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSShadow.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.NSShadow.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}
