// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl AnyUiGestureRecognizerDelegate {
    /// An object that conforms to `UIKit.UIGestureRecognizerDelegate` by `value`'s impl of `UiGestureRecognizerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiGestureRecognizerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiGestureRecognizerDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIGestureRecognizerDelegate`, which a type conforms to through an adapter: `AnyUiGestureRecognizerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIGestureRecognizerDelegate")
)]
pub trait UiGestureRecognizerDelegate: Sized + 'static {
    /// `UIKit.UIGestureRecognizerDelegate.gestureRecognizer(_:shouldBeRequiredToFailBy:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "gestureRecognizer(_:shouldBeRequiredToFailBy:)")
    )]
    fn gesture_recognizer_should_be_required_to_fail_by(
        &self,
        main: MainThread,
        gesture_recognizer: UiGestureRecognizer,
        other_gesture_recognizer: UiGestureRecognizer,
    ) -> bool {
        let _ = (gesture_recognizer, other_gesture_recognizer);
        main.never()
    }

    /// `UIKit.UIGestureRecognizerDelegate.gestureRecognizerShouldBegin(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "gestureRecognizerShouldBegin(_:)")
    )]
    fn gesture_recognizer_should_begin(
        &self,
        main: MainThread,
        gesture_recognizer: UiGestureRecognizer,
    ) -> bool {
        let _ = gesture_recognizer;
        main.never()
    }

    /// `UIKit.UIGestureRecognizerDelegate.gestureRecognizer(_:shouldReceive:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "gestureRecognizer(_:shouldReceive:)")
    )]
    fn gesture_recognizer_should_receive(
        &self,
        main: MainThread,
        gesture_recognizer: UiGestureRecognizer,
        touch: UiTouch,
    ) -> bool {
        let _ = (gesture_recognizer, touch);
        main.never()
    }

    /// `UIKit.UIGestureRecognizerDelegate.gestureRecognizer(_:shouldRecognizeSimultaneouslyWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "gestureRecognizer(_:shouldRecognizeSimultaneouslyWith:)"
        )
    )]
    fn gesture_recognizer_should_recognize_simultaneously_with(
        &self,
        main: MainThread,
        gesture_recognizer: UiGestureRecognizer,
        other_gesture_recognizer: UiGestureRecognizer,
    ) -> bool {
        let _ = (gesture_recognizer, other_gesture_recognizer);
        main.never()
    }

    /// `UIKit.UIGestureRecognizerDelegate.gestureRecognizer(_:shouldRequireFailureOf:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "gestureRecognizer(_:shouldRequireFailureOf:)")
    )]
    fn gesture_recognizer_should_require_failure_of(
        &self,
        main: MainThread,
        gesture_recognizer: UiGestureRecognizer,
        other_gesture_recognizer: UiGestureRecognizer,
    ) -> bool {
        let _ = (gesture_recognizer, other_gesture_recognizer);
        main.never()
    }
}

/// `UIKit.UIGestureRecognizer.State`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIGestureRecognizer.State")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiGestureRecognizerState(pub isize);

impl UiGestureRecognizerState {
    /// `UIKit.UIGestureRecognizer.State.possible`.
    pub const POSSIBLE: UiGestureRecognizerState = UiGestureRecognizerState(0);

    /// `UIKit.UIGestureRecognizer.State.began`.
    pub const BEGAN: UiGestureRecognizerState = UiGestureRecognizerState(1);

    /// `UIKit.UIGestureRecognizer.State.changed`.
    pub const CHANGED: UiGestureRecognizerState = UiGestureRecognizerState(2);

    /// `UIKit.UIGestureRecognizer.State.ended`.
    pub const ENDED: UiGestureRecognizerState = UiGestureRecognizerState(3);

    /// `UIKit.UIGestureRecognizer.State.cancelled`.
    pub const CANCELLED: UiGestureRecognizerState = UiGestureRecognizerState(4);

    /// `UIKit.UIGestureRecognizer.State.failed`.
    pub const FAILED: UiGestureRecognizerState = UiGestureRecognizerState(5);
}
