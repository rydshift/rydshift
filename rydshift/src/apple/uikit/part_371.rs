// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UITouch.Phase"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTouchPhase {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "began"))]
    Began,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "moved"))]
    Moved,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "stationary"))]
    Stationary,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "ended"))]
    Ended,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cancelled"))]
    Cancelled,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "regionEntered"))]
    RegionEntered,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "regionMoved"))]
    RegionMoved,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "regionExited"))]
    RegionExited,
}

/// `UIKit.UITouch.Properties`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UITouch.Properties"))]
pub struct UiTouchProperties {
    pub(crate) absent: Absent,
}

impl Clone for UiTouchProperties {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTouchProperties {
    /// `UIKit.UITouch.Properties.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: isize) -> UiTouchProperties {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UITouch.Properties.force`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "force", main_actor))]
    pub fn force(main: MainThread) -> UiTouchProperties {
        main.never()
    }

    /// `UIKit.UITouch.Properties.azimuth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "azimuth", main_actor)
    )]
    pub fn azimuth(main: MainThread) -> UiTouchProperties {
        main.never()
    }

    /// `UIKit.UITouch.Properties.altitude`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "altitude", main_actor)
    )]
    pub fn altitude(main: MainThread) -> UiTouchProperties {
        main.never()
    }

    /// `UIKit.UITouch.Properties.location`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "location", main_actor)
    )]
    pub fn location(main: MainThread) -> UiTouchProperties {
        main.never()
    }

    /// `UIKit.UITouch.Properties.roll`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "roll", main_actor))]
    pub fn roll(main: MainThread) -> UiTouchProperties {
        main.never()
    }
}

/// `UIKit.UITouch.TouchType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UITouch.TouchType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTouchTouchType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "direct"))]
    Direct,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "indirect"))]
    Indirect,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "pencil"))]
    Pencil,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "indirectPointer"))]
    IndirectPointer,
}
