// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTouch {
    /// `UIKit.UITouch.timestamp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timestamp"))]
    pub fn timestamp(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UITouch.phase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "phase"))]
    pub fn phase(&self) -> UiTouchPhase {
        match self.absent {}
    }

    /// `UIKit.UITouch.tapCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tapCount"))]
    pub fn tap_count(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UITouch.type`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "type"))]
    pub fn type_(&self) -> UiTouchTouchType {
        match self.absent {}
    }

    /// `UIKit.UITouch.majorRadius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "majorRadius"))]
    pub fn major_radius(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UITouch.majorRadiusTolerance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "majorRadiusTolerance"))]
    pub fn major_radius_tolerance(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UITouch.window`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "window"))]
    pub fn window(&self) -> Option<UiWindow> {
        match self.absent {}
    }

    /// `UIKit.UITouch.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UITouch.gestureRecognizers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "gestureRecognizers"))]
    pub fn gesture_recognizers(&self) -> Option<Vec<UiGestureRecognizer>> {
        match self.absent {}
    }

    /// `UIKit.UITouch.location(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "location(in:)"))]
    pub fn location(&self, view: Option<&UiView>) -> CgPoint {
        let _ = view;
        match self.absent {}
    }
}

impl UiTouch {
    /// `UIKit.UITouch.previousLocation(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "previousLocation(in:)"))]
    pub fn previous_location(&self, view: Option<&UiView>) -> CgPoint {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UITouch.preciseLocation(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "preciseLocation(in:)"))]
    pub fn precise_location(&self, view: Option<&UiView>) -> CgPoint {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UITouch.precisePreviousLocation(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "precisePreviousLocation(in:)")
    )]
    pub fn precise_previous_location(&self, view: Option<&UiView>) -> CgPoint {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UITouch.force`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "force"))]
    pub fn force(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UITouch.maximumPossibleForce`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumPossibleForce"))]
    pub fn maximum_possible_force(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UITouch.azimuthAngle(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "azimuthAngle(in:)"))]
    pub fn azimuth_angle(&self, view: Option<&UiView>) -> f64 {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UITouch.azimuthUnitVector(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "azimuthUnitVector(in:)"))]
    pub fn azimuth_unit_vector(&self, view: Option<&UiView>) -> CgVector {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UITouch.altitudeAngle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "altitudeAngle"))]
    pub fn altitude_angle(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UITouch.estimationUpdateIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "estimationUpdateIndex"))]
    pub fn estimation_update_index(&self) -> Option<NsNumber> {
        match self.absent {}
    }

    /// `UIKit.UITouch.estimatedProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "estimatedProperties"))]
    pub fn estimated_properties(&self) -> UiTouchProperties {
        match self.absent {}
    }
}

impl UiTouch {
    /// `UIKit.UITouch.estimatedPropertiesExpectingUpdates`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "estimatedPropertiesExpectingUpdates")
    )]
    pub fn estimated_properties_expecting_updates(&self) -> UiTouchProperties {
        match self.absent {}
    }

    /// `UIKit.UITouch.rollAngle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rollAngle"))]
    pub fn roll_angle(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UITouch.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTouch {
        main.never()
    }
}

/// `UIKit.UITouch.Phase`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UITouch.Phase"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTouchPhase(pub isize);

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
