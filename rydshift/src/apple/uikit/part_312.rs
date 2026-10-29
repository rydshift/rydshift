// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPushBehavior {
    /// `UIKit.UIPushBehavior.init(items:mode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(items:mode:)"))]
    pub fn with_items_mode(
        main: MainThread,
        items: &[&AnyUiDynamicItem],
        mode: UiPushBehaviorMode,
    ) -> UiPushBehavior {
        let _ = (items, mode);
        main.never()
    }

    /// `UIKit.UIPushBehavior.addItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addItem(_:)"))]
    pub fn add_item(&self, item: &AnyUiDynamicItem) {
        let _ = item;
        match self.absent {}
    }

    /// `UIKit.UIPushBehavior.removeItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeItem(_:)"))]
    pub fn remove_item(&self, item: &AnyUiDynamicItem) {
        let _ = item;
        match self.absent {}
    }

    /// `UIKit.UIPushBehavior.items`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "items"))]
    pub fn items(&self) -> Vec<AnyUiDynamicItem> {
        match self.absent {}
    }

    /// `UIKit.UIPushBehavior.targetOffsetFromCenter(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "targetOffsetFromCenter(for:)")
    )]
    pub fn target_offset_from_center(&self, item: &AnyUiDynamicItem) -> UiOffset {
        let _ = item;
        match self.absent {}
    }

    /// `UIKit.UIPushBehavior.setTargetOffsetFromCenter(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setTargetOffsetFromCenter(_:for:)")
    )]
    pub fn set_target_offset_from_center(&self, o: UiOffset, item: &AnyUiDynamicItem) {
        let _ = (o, item);
        match self.absent {}
    }

    /// `UIKit.UIPushBehavior.mode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mode"))]
    pub fn mode(&self) -> UiPushBehaviorMode {
        match self.absent {}
    }

    /// `UIKit.UIPushBehavior.active`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "active"))]
    pub fn active(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIPushBehavior.active`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "active", set))]
    pub fn set_active(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPushBehavior.angle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "angle"))]
    pub fn angle(&self) -> f64 {
        match self.absent {}
    }
}

impl UiPushBehavior {
    /// Sets `UIKit.UIPushBehavior.angle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "angle", set))]
    pub fn set_angle(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPushBehavior.magnitude`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "magnitude"))]
    pub fn magnitude(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIPushBehavior.magnitude`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "magnitude", set))]
    pub fn set_magnitude(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPushBehavior.pushDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pushDirection"))]
    pub fn push_direction(&self) -> CgVector {
        match self.absent {}
    }

    /// Sets `UIKit.UIPushBehavior.pushDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pushDirection", set))]
    pub fn set_push_direction(&self, value: CgVector) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPushBehavior.setAngle(_:magnitude:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAngle(_:magnitude:)"))]
    pub fn set_angle_magnitude(&self, angle: f64, magnitude: f64) {
        let _ = (angle, magnitude);
        match self.absent {}
    }

    /// `UIKit.UIPushBehavior.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPushBehavior {
        main.never()
    }
}

/// `UIKit.UIPushBehavior.Mode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIPushBehavior.Mode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiPushBehaviorMode(pub isize);

impl UiPushBehaviorMode {
    /// `UIKit.UIPushBehavior.Mode.continuous`.
    pub const CONTINUOUS: UiPushBehaviorMode = UiPushBehaviorMode(0);

    /// `UIKit.UIPushBehavior.Mode.instantaneous`.
    pub const INSTANTANEOUS: UiPushBehaviorMode = UiPushBehaviorMode(1);
}

/// `UIKit.UIRectCorner`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIRectCorner", options))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiRectCorner(pub usize);

impl std::ops::BitOr for UiRectCorner {
    type Output = UiRectCorner;

    fn bitor(self, other: UiRectCorner) -> UiRectCorner {
        UiRectCorner(self.0 | other.0)
    }
}

impl UiRectCorner {
    /// `UIKit.UIRectCorner.topLeft`.
    pub const TOP_LEFT: UiRectCorner = UiRectCorner(1);

    /// `UIKit.UIRectCorner.topRight`.
    pub const TOP_RIGHT: UiRectCorner = UiRectCorner(2);

    /// `UIKit.UIRectCorner.bottomLeft`.
    pub const BOTTOM_LEFT: UiRectCorner = UiRectCorner(4);

    /// `UIKit.UIRectCorner.bottomRight`.
    pub const BOTTOM_RIGHT: UiRectCorner = UiRectCorner(8);

    /// `UIKit.UIRectCorner.allCorners`.
    pub const ALL_CORNERS: UiRectCorner = UiRectCorner(18446744073709551615);
}
