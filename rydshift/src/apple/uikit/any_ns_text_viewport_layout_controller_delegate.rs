// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.NSTextViewportLayoutControllerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.NSTextViewportLayoutControllerDelegate")
)]
pub struct AnyNsTextViewportLayoutControllerDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextViewportLayoutControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextViewportLayoutControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextViewportLayoutControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.NSUnderlineStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.NSUnderlineStyle", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsUnderlineStyle(pub isize);

impl std::ops::BitOr for NsUnderlineStyle {
    type Output = NsUnderlineStyle;

    fn bitor(self, other: NsUnderlineStyle) -> NsUnderlineStyle {
        NsUnderlineStyle(self.0 | other.0)
    }
}

impl NsUnderlineStyle {
    /// `UIKit.NSUnderlineStyle.single`.
    pub const SINGLE: NsUnderlineStyle = NsUnderlineStyle(1);

    /// `UIKit.NSUnderlineStyle.thick`.
    pub const THICK: NsUnderlineStyle = NsUnderlineStyle(2);

    /// `UIKit.NSUnderlineStyle.double`.
    pub const DOUBLE: NsUnderlineStyle = NsUnderlineStyle(9);

    /// `UIKit.NSUnderlineStyle.patternDot`.
    pub const PATTERN_DOT: NsUnderlineStyle = NsUnderlineStyle(256);

    /// `UIKit.NSUnderlineStyle.patternDash`.
    pub const PATTERN_DASH: NsUnderlineStyle = NsUnderlineStyle(512);

    /// `UIKit.NSUnderlineStyle.patternDashDot`.
    pub const PATTERN_DASH_DOT: NsUnderlineStyle = NsUnderlineStyle(768);

    /// `UIKit.NSUnderlineStyle.patternDashDotDot`.
    pub const PATTERN_DASH_DOT_DOT: NsUnderlineStyle = NsUnderlineStyle(1024);

    /// `UIKit.NSUnderlineStyle.byWord`.
    pub const BY_WORD: NsUnderlineStyle = NsUnderlineStyle(32768);
}

/// `UIKit.NSWritingDirection`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.NSWritingDirection"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWritingDirection(pub isize);

impl NsWritingDirection {
    /// `UIKit.NSWritingDirection.natural`.
    pub const NATURAL: NsWritingDirection = NsWritingDirection(-1);

    /// `UIKit.NSWritingDirection.leftToRight`.
    pub const LEFT_TO_RIGHT: NsWritingDirection = NsWritingDirection(0);

    /// `UIKit.NSWritingDirection.rightToLeft`.
    pub const RIGHT_TO_LEFT: NsWritingDirection = NsWritingDirection(1);
}

/// `UIKit.NSWritingDirectionFormatType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.NSWritingDirectionFormatType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWritingDirectionFormatType(pub isize);

impl NsWritingDirectionFormatType {
    /// `UIKit.NSWritingDirectionFormatType.embedding`.
    pub const EMBEDDING: NsWritingDirectionFormatType = NsWritingDirectionFormatType(0);

    /// `UIKit.NSWritingDirectionFormatType.override`.
    pub const OVERRIDE: NsWritingDirectionFormatType = NsWritingDirectionFormatType(2);
}

/// `UIKit.NSUIViewToolbarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.NSUIViewToolbarItem", available = "macCatalyst 18.0")
)]
pub struct NsuiViewToolbarItem {
    pub(crate) absent: Absent,
}

impl Clone for NsuiViewToolbarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsuiViewToolbarItem {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsuiViewToolbarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsuiViewToolbarItem {
    /// `UIKit.NSUIViewToolbarItem.uiView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "uiView", available = "macCatalyst 18.0")
    )]
    pub fn ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// Sets `UIKit.NSUIViewToolbarItem.uiView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "uiView", set, available = "macCatalyst 18.0")
    )]
    pub fn set_ui_view(&self, value: &UiView) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UIAccessibility`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIAccessibility"))]
pub struct UiAccessibility {
    pub(crate) absent: Absent,
}

impl Clone for UiAccessibility {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
