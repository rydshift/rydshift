// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiGuidedAccessAccessibilityFeature {
    /// `UIKit.UIGuidedAccessAccessibilityFeature.voiceOver`.
    pub const VOICE_OVER: UiGuidedAccessAccessibilityFeature =
        UiGuidedAccessAccessibilityFeature(1);

    /// `UIKit.UIGuidedAccessAccessibilityFeature.zoom`.
    pub const ZOOM: UiGuidedAccessAccessibilityFeature = UiGuidedAccessAccessibilityFeature(2);

    /// `UIKit.UIGuidedAccessAccessibilityFeature.assistiveTouch`.
    pub const ASSISTIVE_TOUCH: UiGuidedAccessAccessibilityFeature =
        UiGuidedAccessAccessibilityFeature(4);

    /// `UIKit.UIGuidedAccessAccessibilityFeature.invertColors`.
    pub const INVERT_COLORS: UiGuidedAccessAccessibilityFeature =
        UiGuidedAccessAccessibilityFeature(8);

    /// `UIKit.UIGuidedAccessAccessibilityFeature.grayscaleDisplay`.
    pub const GRAYSCALE_DISPLAY: UiGuidedAccessAccessibilityFeature =
        UiGuidedAccessAccessibilityFeature(16);
}

/// `any UIKit.UIGuidedAccessRestrictionDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIGuidedAccessRestrictionDelegate", main_actor)
)]
pub struct AnyUiGuidedAccessRestrictionDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiGuidedAccessRestrictionDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiGuidedAccessRestrictionDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiGuidedAccessRestrictionDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIHoverAutomaticEffect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIHoverAutomaticEffect")
)]
pub struct UiHoverAutomaticEffect {
    pub(crate) absent: Absent,
}

impl Clone for UiHoverAutomaticEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiHoverAutomaticEffect {
    /// `UIKit.UIHoverAutomaticEffect.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiHoverAutomaticEffect {
        platform.never()
    }
}

/// `UIKit.UIHoverGestureRecognizer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIHoverGestureRecognizer", main_actor)
)]
pub struct UiHoverGestureRecognizer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiHoverGestureRecognizer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiHoverGestureRecognizer {
    /// The value as a `UIKit.UIGestureRecognizer`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_gesture_recognizer(&self) -> UiGestureRecognizer {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIHoverGestureRecognizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiHoverGestureRecognizer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiHoverGestureRecognizer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiHoverGestureRecognizer {
    /// `UIKit.UIHoverGestureRecognizer.zOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "zOffset"))]
    pub fn z_offset(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIHoverGestureRecognizer.azimuthAngle(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "azimuthAngle(in:)"))]
    pub fn azimuth_angle(&self, view: Option<&UiView>) -> f64 {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIHoverGestureRecognizer.azimuthUnitVector(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "azimuthUnitVector(in:)"))]
    pub fn azimuth_unit_vector(&self, view: Option<&UiView>) -> CgVector {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIHoverGestureRecognizer.altitudeAngle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "altitudeAngle"))]
    pub fn altitude_angle(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIHoverGestureRecognizer.rollAngle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rollAngle"))]
    pub fn roll_angle(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIHoverGestureRecognizer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiHoverGestureRecognizer {
        main.never()
    }

    /// `UIKit.UIHoverGestureRecognizer.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiHoverGestureRecognizer> {
        let _ = coder;
        main.never()
    }
}

/// `UIKit.UIHoverHighlightEffect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIHoverHighlightEffect")
)]
pub struct UiHoverHighlightEffect {
    pub(crate) absent: Absent,
}

impl Clone for UiHoverHighlightEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiHoverHighlightEffect {
    /// `UIKit.UIHoverHighlightEffect.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiHoverHighlightEffect {
        platform.never()
    }
}

/// `UIKit.UIHoverLiftEffect`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIHoverLiftEffect"))]
pub struct UiHoverLiftEffect {
    pub(crate) absent: Absent,
}

impl Clone for UiHoverLiftEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiHoverLiftEffect {
    /// `UIKit.UIHoverLiftEffect.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiHoverLiftEffect {
        platform.never()
    }
}
