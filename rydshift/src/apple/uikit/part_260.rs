// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiResponder {
    /// `UIKit.UIResponder.printContent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "printContent(_:)"))]
    pub fn print_content(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.rename(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rename(_:)"))]
    pub fn rename(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.duplicate(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "duplicate(_:)"))]
    pub fn duplicate(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.move(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "move(_:)"))]
    pub fn move_(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.export(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "export(_:)"))]
    pub fn export(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.toggleSidebar(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toggleSidebar(_:)"))]
    pub fn toggle_sidebar(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `UIKit.UIResponder.toggleInspector(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "toggleInspector(_:)",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn toggle_inspector(&self, since: SinceIos26_0Catalyst26_0, sender: Option<&NsObject>) {
        let _ = (since, sender);
        match self.absent {}
    }

    /// `UIKit.UIResponder.performClose(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "performClose(_:)",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn perform_close(&self, since: SinceIos26_0Catalyst26_0, sender: Option<&NsObject>) {
        let _ = (since, sender);
        match self.absent {}
    }

    /// `UIKit.UIResponder.showWritingTools(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "showWritingTools(_:)",
            available = "iOS 18.2, macCatalyst 18.2"
        )
    )]
    pub fn show_writing_tools(&self, since: SinceIos18_2Catalyst18_2, sender: &NsObject) {
        let _ = (since, sender);
        match self.absent {}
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
