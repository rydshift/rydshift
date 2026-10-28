// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiGestureRecognizer {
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
}

impl UiGestureRecognizer {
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

/// `UIKit.UIGestureRecognizer.State`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIGestureRecognizer.State")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiGestureRecognizerState {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "possible"))]
    Possible,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "began"))]
    Began,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "changed"))]
    Changed,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "ended"))]
    Ended,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cancelled"))]
    Cancelled,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "failed"))]
    Failed,
}

/// `UIKit.UIGraphicsImageRenderer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIGraphicsImageRenderer")
)]
pub struct UiGraphicsImageRenderer {
    pub(crate) absent: Absent,
}

impl Clone for UiGraphicsImageRenderer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiGraphicsImageRenderer {
    /// The value as a `UIKit.UIGraphicsRenderer`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_graphics_renderer(&self) -> UiGraphicsRenderer {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIGraphicsImageRenderer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiGraphicsImageRenderer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiGraphicsImageRenderer) -> bool {
        let _ = other;
        match self.absent {}
    }
}
