// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsGestureRecognizer {
    /// `AppKit.NSGestureRecognizer.rightMouseDragged(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rightMouseDragged(with:)"))]
    pub fn right_mouse_dragged(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.otherMouseDragged(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "otherMouseDragged(with:)"))]
    pub fn other_mouse_dragged(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.mouseCancelled(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "mouseCancelled(with:)", available = "macOS 26.0")
    )]
    pub fn mouse_cancelled(&self, since: SinceMacos26_0, event: &NsEvent) {
        let _ = (since, event);
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.keyDown(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "keyDown(with:)"))]
    pub fn key_down(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.keyUp(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "keyUp(with:)"))]
    pub fn key_up(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.flagsChanged(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "flagsChanged(with:)"))]
    pub fn flags_changed(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.tabletPoint(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tabletPoint(with:)"))]
    pub fn tablet_point(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.magnify(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "magnify(with:)"))]
    pub fn magnify(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.rotate(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rotate(with:)"))]
    pub fn rotate(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.pressureChange(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pressureChange(with:)"))]
    pub fn pressure_change(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }
}

impl NsGestureRecognizer {
    /// `AppKit.NSGestureRecognizer.touchesBegan(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "touchesBegan(with:)"))]
    pub fn touches_began(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.touchesMoved(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "touchesMoved(with:)"))]
    pub fn touches_moved(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.touchesEnded(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "touchesEnded(with:)"))]
    pub fn touches_ended(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.touchesCancelled(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "touchesCancelled(with:)"))]
    pub fn touches_cancelled(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsGestureRecognizer {
        main.never()
    }

    /// `AppKit.NSGestureRecognizer.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `any AppKit.NSGestureRecognizerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSGestureRecognizerDelegate")
)]
pub struct AnyNsGestureRecognizerDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsGestureRecognizerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsGestureRecognizerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsGestureRecognizerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsGestureRecognizerDelegate {
    /// An object that conforms to `AppKit.NSGestureRecognizerDelegate` by `value`'s impl of `NsGestureRecognizerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsGestureRecognizerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyNsGestureRecognizerDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSGestureRecognizerDelegate`, which a type conforms to through an adapter: `AnyNsGestureRecognizerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSGestureRecognizerDelegate")
)]
pub trait NsGestureRecognizerDelegate: Sized + 'static {
    optional_requirement!("gestureRecognizer(_:shouldAttemptToRecognizeWith:)" fn gesture_recognizer_should_attempt_to_recognize_with(&self, main: MainThread, gesture_recognizer: NsGestureRecognizer, event: NsEvent) -> bool);
    optional_requirement!("gestureRecognizer(_:shouldBeRequiredToFailBy:)" fn gesture_recognizer_should_be_required_to_fail_by(&self, main: MainThread, gesture_recognizer: NsGestureRecognizer, other_gesture_recognizer: NsGestureRecognizer) -> bool);
    optional_requirement!("gestureRecognizerShouldBegin(_:)" fn gesture_recognizer_should_begin(&self, main: MainThread, gesture_recognizer: NsGestureRecognizer) -> bool);
    optional_requirement!("gestureRecognizer(_:shouldReceive:)" fn gesture_recognizer_should_receive(&self, main: MainThread, gesture_recognizer: NsGestureRecognizer, touch: NsTouch) -> bool);
    optional_requirement!("gestureRecognizer(_:shouldRecognizeSimultaneouslyWith:)" fn gesture_recognizer_should_recognize_simultaneously_with(&self, main: MainThread, gesture_recognizer: NsGestureRecognizer, other_gesture_recognizer: NsGestureRecognizer) -> bool);
    optional_requirement!("gestureRecognizer(_:shouldRequireFailureOf:)" fn gesture_recognizer_should_require_failure_of(&self, main: MainThread, gesture_recognizer: NsGestureRecognizer, other_gesture_recognizer: NsGestureRecognizer) -> bool);
}

/// `AppKit.NSGestureRecognizer.State`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSGestureRecognizer.State")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsGestureRecognizerState(pub isize);
