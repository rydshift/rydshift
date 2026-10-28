// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiFontWidth {
    /// `UIKit.UIFont.Width.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: f64) -> UiFontWidth {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIFont.Width.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: f64) -> UiFontWidth {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIFont.Width.condensed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "condensed"))]
    pub fn condensed(platform: Platform) -> UiFontWidth {
        platform.never()
    }

    /// `UIKit.UIFont.Width.standard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standard"))]
    pub fn standard(platform: Platform) -> UiFontWidth {
        platform.never()
    }

    /// `UIKit.UIFont.Width.expanded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "expanded"))]
    pub fn expanded(platform: Platform) -> UiFontWidth {
        platform.never()
    }

    /// `UIKit.UIFont.Width.compressed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "compressed"))]
    pub fn compressed(platform: Platform) -> UiFontWidth {
        platform.never()
    }
}

/// `UIKit.UIForceTouchCapability`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIForceTouchCapability"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiForceTouchCapability(pub isize);

impl UiForceTouchCapability {
    /// `UIKit.UIForceTouchCapability.unknown`.
    pub const UNKNOWN: UiForceTouchCapability = UiForceTouchCapability(0);

    /// `UIKit.UIForceTouchCapability.unavailable`.
    pub const UNAVAILABLE: UiForceTouchCapability = UiForceTouchCapability(1);

    /// `UIKit.UIForceTouchCapability.available`.
    pub const AVAILABLE: UiForceTouchCapability = UiForceTouchCapability(2);
}

/// `UIKit.UIGestureRecognizer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIGestureRecognizer", main_actor)
)]
pub struct UiGestureRecognizer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiGestureRecognizer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiGestureRecognizer {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIGestureRecognizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiGestureRecognizer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiGestureRecognizer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiGestureRecognizer {
    /// `UIKit.UIGestureRecognizer.ignore(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "ignore(_:for:)"))]
    pub fn ignore_for_ui_touch_ui_event(&self, touch: &UiTouch, event: &UiEvent) {
        let _ = (touch, event);
        match self.absent {}
    }

    /// `UIKit.UIGestureRecognizer.ignore(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "ignore(_:for:)"))]
    pub fn ignore_for_ui_press_ui_presses_event(&self, button: &UiPress, event: &UiPressesEvent) {
        let _ = (button, event);
        match self.absent {}
    }

    /// `UIKit.UIGestureRecognizer.reset()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reset()"))]
    pub fn reset(&self) {
        match self.absent {}
    }

    /// `UIKit.UIGestureRecognizer.canPrevent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "canPrevent(_:)"))]
    pub fn can_prevent(&self, prevented_gesture_recognizer: &UiGestureRecognizer) -> bool {
        let _ = prevented_gesture_recognizer;
        match self.absent {}
    }

    /// `UIKit.UIGestureRecognizer.canBePrevented(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "canBePrevented(by:)"))]
    pub fn can_be_prevented(&self, preventing_gesture_recognizer: &UiGestureRecognizer) -> bool {
        let _ = preventing_gesture_recognizer;
        match self.absent {}
    }

    /// `UIKit.UIGestureRecognizer.shouldRequireFailure(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "shouldRequireFailure(of:)"))]
    pub fn should_require_failure(&self, other_gesture_recognizer: &UiGestureRecognizer) -> bool {
        let _ = other_gesture_recognizer;
        match self.absent {}
    }

    /// `UIKit.UIGestureRecognizer.shouldBeRequiredToFail(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "shouldBeRequiredToFail(by:)"))]
    pub fn should_be_required_to_fail(
        &self,
        other_gesture_recognizer: &UiGestureRecognizer,
    ) -> bool {
        let _ = other_gesture_recognizer;
        match self.absent {}
    }

    /// `UIKit.UIGestureRecognizer.shouldReceive(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "shouldReceive(_:)"))]
    pub fn should_receive(&self, event: &UiEvent) -> bool {
        let _ = event;
        match self.absent {}
    }

    /// `UIKit.UIGestureRecognizer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiGestureRecognizer {
        main.never()
    }

    /// `UIKit.UIGestureRecognizer.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiGestureRecognizer> {
        let _ = coder;
        main.never()
    }
}
