// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextTabOptionKey {
    /// `UIKit.NSTextTab.OptionKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsTextTabOptionKey {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.NSTextTab.OptionKey.columnTerminators`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "columnTerminators"))]
    pub fn column_terminators(platform: Platform) -> NsTextTabOptionKey {
        platform.never()
    }
}

/// `UIKit.NSTextViewportLayoutController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.NSTextViewportLayoutController")
)]
pub struct NsTextViewportLayoutController {
    pub(crate) absent: Absent,
}

impl Clone for NsTextViewportLayoutController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextViewportLayoutController {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSTextViewportLayoutController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextViewportLayoutController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextViewportLayoutController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextViewportLayoutController {
    /// `UIKit.NSTextViewportLayoutController.init(textLayoutManager:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textLayoutManager:)"))]
    pub fn with_text_layout_manager(
        platform: Platform,
        text_layout_manager: &NsTextLayoutManager,
    ) -> NsTextViewportLayoutController {
        let _ = text_layout_manager;
        platform.never()
    }

    /// `UIKit.NSTextViewportLayoutController.textLayoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLayoutManager"))]
    pub fn text_layout_manager(&self) -> Option<NsTextLayoutManager> {
        match self.absent {}
    }

    /// `UIKit.NSTextViewportLayoutController.viewportBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewportBounds"))]
    pub fn viewport_bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.NSTextViewportLayoutController.viewportRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewportRange"))]
    pub fn viewport_range(&self) -> Option<NsTextRange> {
        match self.absent {}
    }

    /// `UIKit.NSTextViewportLayoutController.layoutViewport()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "layoutViewport()"))]
    pub fn layout_viewport(&self) {
        match self.absent {}
    }

    /// `UIKit.NSTextViewportLayoutController.adjustViewport(byVerticalOffset:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "adjustViewport(byVerticalOffset:)")
    )]
    pub fn adjust_viewport(&self, vertical_offset: f64) {
        let _ = vertical_offset;
        match self.absent {}
    }
}

/// `UIKit.NSUnderlineStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.NSUnderlineStyle"))]
pub struct NsUnderlineStyle {
    pub(crate) absent: Absent,
}

impl Clone for NsUnderlineStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsUnderlineStyle {
    /// `UIKit.NSUnderlineStyle.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> NsUnderlineStyle {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.NSUnderlineStyle.single`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "single"))]
    pub fn single(platform: Platform) -> NsUnderlineStyle {
        platform.never()
    }

    /// `UIKit.NSUnderlineStyle.thick`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "thick"))]
    pub fn thick(platform: Platform) -> NsUnderlineStyle {
        platform.never()
    }

    /// `UIKit.NSUnderlineStyle.double`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "double"))]
    pub fn double(platform: Platform) -> NsUnderlineStyle {
        platform.never()
    }

    /// `UIKit.NSUnderlineStyle.patternDot`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "patternDot"))]
    pub fn pattern_dot(platform: Platform) -> NsUnderlineStyle {
        platform.never()
    }

    /// `UIKit.NSUnderlineStyle.patternDash`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "patternDash"))]
    pub fn pattern_dash(platform: Platform) -> NsUnderlineStyle {
        platform.never()
    }

    /// `UIKit.NSUnderlineStyle.patternDashDot`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "patternDashDot"))]
    pub fn pattern_dash_dot(platform: Platform) -> NsUnderlineStyle {
        platform.never()
    }

    /// `UIKit.NSUnderlineStyle.patternDashDotDot`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "patternDashDotDot"))]
    pub fn pattern_dash_dot_dot(platform: Platform) -> NsUnderlineStyle {
        platform.never()
    }

    /// `UIKit.NSUnderlineStyle.byWord`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "byWord"))]
    pub fn by_word(platform: Platform) -> NsUnderlineStyle {
        platform.never()
    }
}

/// `UIKit.NSWritingDirection`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.NSWritingDirection"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsWritingDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "natural"))]
    Natural,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leftToRight"))]
    LeftToRight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rightToLeft"))]
    RightToLeft,
}

/// `UIKit.NSWritingDirectionFormatType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.NSWritingDirectionFormatType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsWritingDirectionFormatType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "embedding"))]
    Embedding,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "override"))]
    Override,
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
