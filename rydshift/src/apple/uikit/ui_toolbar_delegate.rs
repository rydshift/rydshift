// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIToolbarDelegate`, which a type conforms to through an adapter: `AnyUiToolbarDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "UIKit.UIToolbarDelegate"))]
pub trait UiToolbarDelegate: Sized + 'static {
    /// `UIKit.UIToolbarDelegate.position(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "position(for:)"))]
    fn position(&self, main: MainThread, bar: AnyUiBarPositioning) -> UiBarPosition {
        let _ = bar;
        main.never()
    }
}

/// `UIKit.UITouch`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UITouch", main_actor))]
pub struct UiTouch {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTouch {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTouch {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITouch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTouch> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTouch) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
