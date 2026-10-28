// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `UIKit.UIGestureRecognizer.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiGestureRecognizerDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIGestureRecognizer.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiGestureRecognizerDelegate>) {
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
}

impl UiGestureRecognizer {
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

    /// Sets `UIKit.UIGestureRecognizer.delaysTouchesEnded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delaysTouchesEnded", set))]
    pub fn set_delays_touches_ended(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIGestureRecognizer.allowedTouchTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedTouchTypes"))]
    pub fn allowed_touch_types(&self) -> Vec<NsNumber> {
        match self.absent {}
    }

    /// Sets `UIKit.UIGestureRecognizer.allowedTouchTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedTouchTypes", set))]
    pub fn set_allowed_touch_types(&self, value: &[&NsNumber]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIGestureRecognizer.allowedPressTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedPressTypes"))]
    pub fn allowed_press_types(&self) -> Vec<NsNumber> {
        match self.absent {}
    }

    /// Sets `UIKit.UIGestureRecognizer.allowedPressTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedPressTypes", set))]
    pub fn set_allowed_press_types(&self, value: &[&NsNumber]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIGestureRecognizer.requiresExclusiveTouchType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "requiresExclusiveTouchType")
    )]
    pub fn requires_exclusive_touch_type(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIGestureRecognizer.requiresExclusiveTouchType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "requiresExclusiveTouchType", set)
    )]
    pub fn set_requires_exclusive_touch_type(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIGestureRecognizer.require(toFail:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "require(toFail:)"))]
    pub fn require(&self, other_gesture_recognizer: &UiGestureRecognizer) {
        let _ = other_gesture_recognizer;
        match self.absent {}
    }
}

impl UiGestureRecognizer {
    /// `UIKit.UIGestureRecognizer.location(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "location(in:)"))]
    pub fn location_in(&self, view: Option<&UiView>) -> CgPoint {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIGestureRecognizer.numberOfTouches`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfTouches"))]
    pub fn number_of_touches(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIGestureRecognizer.location(ofTouch:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "location(ofTouch:in:)"))]
    pub fn location_of_touch_in(&self, touch_index: isize, view: Option<&UiView>) -> CgPoint {
        let _ = (touch_index, view);
        match self.absent {}
    }

    /// `UIKit.UIGestureRecognizer.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIGestureRecognizer.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name", set))]
    pub fn set_name(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIGestureRecognizer.modifierFlags`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "modifierFlags"))]
    pub fn modifier_flags(&self) -> UiKeyModifierFlags {
        match self.absent {}
    }

    /// `UIKit.UIGestureRecognizer.buttonMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonMask"))]
    pub fn button_mask(&self) -> UiEventButtonMask {
        match self.absent {}
    }
}

/// `any UIKit.UIGestureRecognizerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIGestureRecognizerDelegate", main_actor)
)]
pub struct AnyUiGestureRecognizerDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiGestureRecognizerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiGestureRecognizerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiGestureRecognizerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}
