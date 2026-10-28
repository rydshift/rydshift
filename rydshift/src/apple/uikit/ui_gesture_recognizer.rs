// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiGestureRecognizer {
    /// `UIKit.UIGestureRecognizer.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state"))]
    pub fn state(&self) -> UiGestureRecognizerState {
        match self.absent {}
    }

    /// Sets `UIKit.UIGestureRecognizer.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state", set))]
    pub fn set_state(&self, value: UiGestureRecognizerState) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIGestureRecognizer.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIGestureRecognizer.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIGestureRecognizer.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIGestureRecognizer.cancelsTouchesInView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cancelsTouchesInView"))]
    pub fn cancels_touches_in_view(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIGestureRecognizer.cancelsTouchesInView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cancelsTouchesInView", set))]
    pub fn set_cancels_touches_in_view(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIGestureRecognizer.delaysTouchesBegan`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delaysTouchesBegan"))]
    pub fn delays_touches_began(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIGestureRecognizer.delaysTouchesBegan`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delaysTouchesBegan", set))]
    pub fn set_delays_touches_began(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIGestureRecognizer.delaysTouchesEnded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delaysTouchesEnded"))]
    pub fn delays_touches_ended(&self) -> bool {
        match self.absent {}
    }
}
