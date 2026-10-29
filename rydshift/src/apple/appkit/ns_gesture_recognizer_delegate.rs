// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSGestureRecognizerDelegate`, which a type conforms to through an adapter: `AnyNsGestureRecognizerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSGestureRecognizerDelegate")
)]
pub trait NsGestureRecognizerDelegate: Sized + 'static {
    /// `AppKit.NSGestureRecognizerDelegate.gestureRecognizer(_:shouldAttemptToRecognizeWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "gestureRecognizer(_:shouldAttemptToRecognizeWith:)")
    )]
    fn gesture_recognizer_should_attempt_to_recognize_with(
        &self,
        main: MainThread,
        gesture_recognizer: NsGestureRecognizer,
        event: NsEvent,
    ) -> bool {
        let _ = (gesture_recognizer, event);
        main.never()
    }

    /// `AppKit.NSGestureRecognizerDelegate.gestureRecognizer(_:shouldBeRequiredToFailBy:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "gestureRecognizer(_:shouldBeRequiredToFailBy:)")
    )]
    fn gesture_recognizer_should_be_required_to_fail_by(
        &self,
        main: MainThread,
        gesture_recognizer: NsGestureRecognizer,
        other_gesture_recognizer: NsGestureRecognizer,
    ) -> bool {
        let _ = (gesture_recognizer, other_gesture_recognizer);
        main.never()
    }

    /// `AppKit.NSGestureRecognizerDelegate.gestureRecognizerShouldBegin(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "gestureRecognizerShouldBegin(_:)")
    )]
    fn gesture_recognizer_should_begin(
        &self,
        main: MainThread,
        gesture_recognizer: NsGestureRecognizer,
    ) -> bool {
        let _ = gesture_recognizer;
        main.never()
    }

    /// `AppKit.NSGestureRecognizerDelegate.gestureRecognizer(_:shouldReceive:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "gestureRecognizer(_:shouldReceive:)")
    )]
    fn gesture_recognizer_should_receive(
        &self,
        main: MainThread,
        gesture_recognizer: NsGestureRecognizer,
        touch: NsTouch,
    ) -> bool {
        let _ = (gesture_recognizer, touch);
        main.never()
    }

    /// `AppKit.NSGestureRecognizerDelegate.gestureRecognizer(_:shouldRecognizeSimultaneouslyWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "gestureRecognizer(_:shouldRecognizeSimultaneouslyWith:)"
        )
    )]
    fn gesture_recognizer_should_recognize_simultaneously_with(
        &self,
        main: MainThread,
        gesture_recognizer: NsGestureRecognizer,
        other_gesture_recognizer: NsGestureRecognizer,
    ) -> bool {
        let _ = (gesture_recognizer, other_gesture_recognizer);
        main.never()
    }

    /// `AppKit.NSGestureRecognizerDelegate.gestureRecognizer(_:shouldRequireFailureOf:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "gestureRecognizer(_:shouldRequireFailureOf:)")
    )]
    fn gesture_recognizer_should_require_failure_of(
        &self,
        main: MainThread,
        gesture_recognizer: NsGestureRecognizer,
        other_gesture_recognizer: NsGestureRecognizer,
    ) -> bool {
        let _ = (gesture_recognizer, other_gesture_recognizer);
        main.never()
    }
}

/// `AppKit.NSGestureRecognizer.State`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSGestureRecognizer.State")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsGestureRecognizerState(pub isize);

impl NsGestureRecognizerState {
    /// `AppKit.NSGestureRecognizer.State.possible`.
    pub const POSSIBLE: NsGestureRecognizerState = NsGestureRecognizerState(0);

    /// `AppKit.NSGestureRecognizer.State.began`.
    pub const BEGAN: NsGestureRecognizerState = NsGestureRecognizerState(1);

    /// `AppKit.NSGestureRecognizer.State.changed`.
    pub const CHANGED: NsGestureRecognizerState = NsGestureRecognizerState(2);

    /// `AppKit.NSGestureRecognizer.State.ended`.
    pub const ENDED: NsGestureRecognizerState = NsGestureRecognizerState(3);

    /// `AppKit.NSGestureRecognizer.State.cancelled`.
    pub const CANCELLED: NsGestureRecognizerState = NsGestureRecognizerState(4);

    /// `AppKit.NSGestureRecognizer.State.failed`.
    pub const FAILED: NsGestureRecognizerState = NsGestureRecognizerState(5);
}

/// `AppKit.NSGlyphGenerator`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSGlyphGenerator"))]
pub struct NsGlyphGenerator {
    pub(crate) absent: Absent,
}

impl Clone for NsGlyphGenerator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsGlyphGenerator {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSGlyphGenerator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsGlyphGenerator> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsGlyphGenerator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsGlyphGenerator {
    /// `AppKit.NSGlyphGenerator.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(platform: Platform) -> NsGlyphGenerator {
        platform.never()
    }

    /// `AppKit.NSGlyphGenerator.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsGlyphGenerator {
        platform.never()
    }
}

/// `AppKit.NSGlyphInfo`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSGlyphInfo"))]
pub struct NsGlyphInfo {
    pub(crate) absent: Absent,
}

impl Clone for NsGlyphInfo {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsGlyphInfo {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSGlyphInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsGlyphInfo> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsGlyphInfo) -> bool {
        let _ = other;
        match self.absent {}
    }
}
