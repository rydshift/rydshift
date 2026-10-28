// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiResponder {
    /// `UIKit.UIResponder.textInputMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textInputMode"))]
    pub fn text_input_mode(&self) -> Option<UiTextInputMode> {
        match self.absent {}
    }

    /// `UIKit.UIResponder.textInputContextIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "textInputContextIdentifier")
    )]
    pub fn text_input_context_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIResponder.clearTextInputContextIdentifier(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "clearTextInputContextIdentifier(_:)")
    )]
    pub fn clear_text_input_context_identifier(main: MainThread, identifier: &str) {
        let _ = identifier;
        main.never()
    }

    /// `UIKit.UIResponder.reloadInputViews()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadInputViews()"))]
    pub fn reload_input_views(&self) {
        match self.absent {}
    }

    /// `UIKit.UIResponder.userActivity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "userActivity"))]
    pub fn user_activity(&self) -> Option<NsUserActivity> {
        match self.absent {}
    }

    /// Sets `UIKit.UIResponder.userActivity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "userActivity", set))]
    pub fn set_user_activity(&self, value: Option<&NsUserActivity>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIResponder.updateUserActivityState(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateUserActivityState(_:)"))]
    pub fn update_user_activity_state(&self, activity: &NsUserActivity) {
        let _ = activity;
        match self.absent {}
    }

    /// `UIKit.UIResponder.restoreUserActivityState(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "restoreUserActivityState(_:)")
    )]
    pub fn restore_user_activity_state(&self, activity: &NsUserActivity) {
        let _ = activity;
        match self.absent {}
    }

    /// `UIKit.UIResponder.captureTextFromCamera(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "captureTextFromCamera(_:)"))]
    pub fn capture_text_from_camera(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiResponder {
        main.never()
    }
}

/// `UIKit.UIReturnKeyType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIReturnKeyType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiReturnKeyType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "go"))]
    Go,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "google"))]
    Google,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "join"))]
    Join,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "next"))]
    Next,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "route"))]
    Route,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "search"))]
    Search,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "send"))]
    Send,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "yahoo"))]
    Yahoo,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "done"))]
    Done,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "emergencyCall"))]
    EmergencyCall,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "continue"))]
    Continue,
}

/// `UIKit.UIRotationGestureRecognizer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIRotationGestureRecognizer", main_actor)
)]
pub struct UiRotationGestureRecognizer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiRotationGestureRecognizer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiRotationGestureRecognizer {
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

    /// The value, where `object` is a `UIKit.UIRotationGestureRecognizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiRotationGestureRecognizer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiRotationGestureRecognizer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiRotationGestureRecognizer {
    /// `UIKit.UIRotationGestureRecognizer.rotation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rotation"))]
    pub fn rotation(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIRotationGestureRecognizer.rotation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rotation", set))]
    pub fn set_rotation(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIRotationGestureRecognizer.velocity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "velocity"))]
    pub fn velocity(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIRotationGestureRecognizer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiRotationGestureRecognizer {
        main.never()
    }

    /// `UIKit.UIRotationGestureRecognizer.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiRotationGestureRecognizer> {
        let _ = coder;
        main.never()
    }
}
