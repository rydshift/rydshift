// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTouchPhase {
    /// `UIKit.UITouch.Phase.began`.
    pub const BEGAN: UiTouchPhase = UiTouchPhase(0);

    /// `UIKit.UITouch.Phase.moved`.
    pub const MOVED: UiTouchPhase = UiTouchPhase(1);

    /// `UIKit.UITouch.Phase.stationary`.
    pub const STATIONARY: UiTouchPhase = UiTouchPhase(2);

    /// `UIKit.UITouch.Phase.ended`.
    pub const ENDED: UiTouchPhase = UiTouchPhase(3);

    /// `UIKit.UITouch.Phase.cancelled`.
    pub const CANCELLED: UiTouchPhase = UiTouchPhase(4);

    /// `UIKit.UITouch.Phase.regionEntered`.
    pub const REGION_ENTERED: UiTouchPhase = UiTouchPhase(5);

    /// `UIKit.UITouch.Phase.regionMoved`.
    pub const REGION_MOVED: UiTouchPhase = UiTouchPhase(6);

    /// `UIKit.UITouch.Phase.regionExited`.
    pub const REGION_EXITED: UiTouchPhase = UiTouchPhase(7);
}

/// `UIKit.UITouch.Properties`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITouch.Properties", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTouchProperties(pub isize);

impl std::ops::BitOr for UiTouchProperties {
    type Output = UiTouchProperties;

    fn bitor(self, other: UiTouchProperties) -> UiTouchProperties {
        UiTouchProperties(self.0 | other.0)
    }
}

impl UiTouchProperties {
    /// `UIKit.UITouch.Properties.force`.
    pub const FORCE: UiTouchProperties = UiTouchProperties(1);

    /// `UIKit.UITouch.Properties.azimuth`.
    pub const AZIMUTH: UiTouchProperties = UiTouchProperties(2);

    /// `UIKit.UITouch.Properties.altitude`.
    pub const ALTITUDE: UiTouchProperties = UiTouchProperties(4);

    /// `UIKit.UITouch.Properties.location`.
    pub const LOCATION: UiTouchProperties = UiTouchProperties(8);

    /// `UIKit.UITouch.Properties.roll`.
    pub const ROLL: UiTouchProperties = UiTouchProperties(16);
}

/// `UIKit.UITouch.TouchType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UITouch.TouchType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTouchTouchType(pub isize);

impl UiTouchTouchType {
    /// `UIKit.UITouch.TouchType.direct`.
    pub const DIRECT: UiTouchTouchType = UiTouchTouchType(0);

    /// `UIKit.UITouch.TouchType.indirect`.
    pub const INDIRECT: UiTouchTouchType = UiTouchTouchType(1);

    /// `UIKit.UITouch.TouchType.pencil`.
    pub const PENCIL: UiTouchTouchType = UiTouchTouchType(2);

    /// `UIKit.UITouch.TouchType.indirectPointer`.
    pub const INDIRECT_POINTER: UiTouchTouchType = UiTouchTouchType(3);
}

/// `UIKit.UITrackingLayoutGuide`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITrackingLayoutGuide", main_actor)
)]
pub struct UiTrackingLayoutGuide {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTrackingLayoutGuide {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTrackingLayoutGuide {
    /// The value as a `UIKit.UILayoutGuide`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_layout_guide(&self) -> UiLayoutGuide {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITrackingLayoutGuide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTrackingLayoutGuide> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTrackingLayoutGuide) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTrackingLayoutGuide {
    /// `UIKit.UITrackingLayoutGuide.setConstraints(_:activeWhenNearEdge:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setConstraints(_:activeWhenNearEdge:)")
    )]
    pub fn set_constraints_active_when_near_edge(
        &self,
        tracking_constraints: &[&NsLayoutConstraint],
        edge: NsDirectionalRectEdge,
    ) {
        let _ = (tracking_constraints, edge);
        match self.absent {}
    }

    /// `UIKit.UITrackingLayoutGuide.constraints(activeWhenNearEdge:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "constraints(activeWhenNearEdge:)")
    )]
    pub fn constraints_active_when_near_edge(
        &self,
        edge: NsDirectionalRectEdge,
    ) -> Vec<NsLayoutConstraint> {
        let _ = edge;
        match self.absent {}
    }

    /// `UIKit.UITrackingLayoutGuide.setConstraints(_:activeWhenAwayFrom:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setConstraints(_:activeWhenAwayFrom:)")
    )]
    pub fn set_constraints_active_when_away_from(
        &self,
        tracking_constraints: &[&NsLayoutConstraint],
        edge: NsDirectionalRectEdge,
    ) {
        let _ = (tracking_constraints, edge);
        match self.absent {}
    }

    /// `UIKit.UITrackingLayoutGuide.constraints(activeWhenAwayFrom:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "constraints(activeWhenAwayFrom:)")
    )]
    pub fn constraints_active_when_away_from(
        &self,
        edge: NsDirectionalRectEdge,
    ) -> Vec<NsLayoutConstraint> {
        let _ = edge;
        match self.absent {}
    }

    /// `UIKit.UITrackingLayoutGuide.removeAllTrackedConstraints()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeAllTrackedConstraints()")
    )]
    pub fn remove_all_tracked_constraints(&self) {
        match self.absent {}
    }

    /// `UIKit.UITrackingLayoutGuide.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiTrackingLayoutGuide> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UITrackingLayoutGuide.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTrackingLayoutGuide {
        main.never()
    }
}

/// `UIKit.UITraitAccessibilityContrast`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UITraitAccessibilityContrast")
)]
pub struct UiTraitAccessibilityContrast {
    pub(crate) absent: Absent,
}

impl Clone for UiTraitAccessibilityContrast {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
