// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIBarMetrics`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIBarMetrics"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiBarMetrics {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "compact"))]
    Compact,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "defaultPrompt"))]
    DefaultPrompt,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "compactPrompt"))]
    CompactPrompt,
}

/// `UIKit.UIBarPosition`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIBarPosition"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiBarPosition {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "any"))]
    Any,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottom"))]
    Bottom,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "top"))]
    Top,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "topAttached"))]
    TopAttached,
}

/// `UIKit.UIBarStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIBarStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiBarStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "black"))]
    Black,
}

/// `UIKit.UIBaselineAdjustment`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIBaselineAdjustment"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiBaselineAdjustment {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alignBaselines"))]
    AlignBaselines,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alignCenters"))]
    AlignCenters,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
}

/// `UIKit.UIBehavioralStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIBehavioralStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiBehavioralStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "pad"))]
    Pad,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "mac"))]
    Mac,
}

/// `UIKit.UIBezierPath`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIBezierPath"))]
pub struct UiBezierPath {
    pub(crate) absent: Absent,
}

impl Clone for UiBezierPath {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiBezierPath {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIBezierPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiBezierPath> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiBezierPath) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiBezierPath {
    /// `UIKit.UIBezierPath.init(rect:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rect:)"))]
    pub fn with_rect(platform: Platform, rect: CgRect) -> UiBezierPath {
        let _ = rect;
        platform.never()
    }

    /// `UIKit.UIBezierPath.init(ovalIn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(ovalIn:)"))]
    pub fn with_oval_in(platform: Platform, rect: CgRect) -> UiBezierPath {
        let _ = rect;
        platform.never()
    }

    /// `UIKit.UIBezierPath.init(roundedRect:cornerRadius:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(roundedRect:cornerRadius:)")
    )]
    pub fn with_rounded_rect_corner_radius(
        platform: Platform,
        rect: CgRect,
        corner_radius: f64,
    ) -> UiBezierPath {
        let _ = (rect, corner_radius);
        platform.never()
    }

    /// `UIKit.UIBezierPath.init(roundedRect:byRoundingCorners:cornerRadii:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(roundedRect:byRoundingCorners:cornerRadii:)")
    )]
    pub fn with_rounded_rect_by_rounding_corners_corner_radii(
        platform: Platform,
        rect: CgRect,
        corners: &UiRectCorner,
        corner_radii: CgSize,
    ) -> UiBezierPath {
        let _ = (rect, corners, corner_radii);
        platform.never()
    }

    /// `UIKit.UIBezierPath.init(arcCenter:radius:startAngle:endAngle:clockwise:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(arcCenter:radius:startAngle:endAngle:clockwise:)")
    )]
    pub fn with_arc_center_radius_start_angle_end_angle_clockwise(
        platform: Platform,
        center: CgPoint,
        radius: f64,
        start_angle: f64,
        end_angle: f64,
        clockwise: bool,
    ) -> UiBezierPath {
        let _ = (center, radius, start_angle, end_angle, clockwise);
        platform.never()
    }

    /// `UIKit.UIBezierPath.init(cgPath:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgPath:)"))]
    pub fn with_cg_path(platform: Platform, cg_path: &CgPath) -> UiBezierPath {
        let _ = cg_path;
        platform.never()
    }

    /// `UIKit.UIBezierPath.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiBezierPath {
        platform.never()
    }

    /// `UIKit.UIBezierPath.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UiBezierPath> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.UIBezierPath.cgPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cgPath"))]
    pub fn cg_path(&self) -> CgPath {
        match self.absent {}
    }

    /// Sets `UIKit.UIBezierPath.cgPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cgPath", set))]
    pub fn set_cg_path(&self, value: &CgPath) {
        let _ = value;
        match self.absent {}
    }
}
