// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSPageController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSPageController", main_actor)
)]
pub struct NsPageController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsPageController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsPageController {
    /// The value as a `AppKit.NSViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view_controller(&self) -> NsViewController {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPageController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPageController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPageController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPageController {
    /// `AppKit.NSPageController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsPageControllerDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPageController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsPageControllerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPageController.selectedViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedViewController"))]
    pub fn selected_view_controller(&self) -> Option<NsViewController> {
        match self.absent {}
    }

    /// `AppKit.NSPageController.transitionStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transitionStyle"))]
    pub fn transition_style(&self) -> NsPageControllerTransitionStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSPageController.transitionStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transitionStyle", set))]
    pub fn set_transition_style(&self, value: NsPageControllerTransitionStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPageController.selectedIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedIndex"))]
    pub fn selected_index(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSPageController.selectedIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedIndex", set))]
    pub fn set_selected_index(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPageController.navigateForward(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "navigateForward(to:)"))]
    pub fn navigate_forward_to(&self, object: &NsObject) {
        let _ = object;
        match self.absent {}
    }

    /// `AppKit.NSPageController.completeTransition()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "completeTransition()"))]
    pub fn complete_transition(&self) {
        match self.absent {}
    }

    /// `AppKit.NSPageController.navigateBack(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "navigateBack(_:)"))]
    pub fn navigate_back(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}

impl NsPageController {
    /// `AppKit.NSPageController.navigateForward(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "navigateForward(_:)"))]
    pub fn navigate_forward(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSPageController.takeSelectedIndexFrom(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "takeSelectedIndexFrom(_:)"))]
    pub fn take_selected_index_from(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSPageController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsPageController> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSPageController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsPageController {
        main.never()
    }

    /// `AppKit.NSPageController.animator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "animator()"))]
    pub fn animator(&self) -> NsPageController {
        match self.absent {}
    }
}

/// `any AppKit.NSPageControllerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSPageControllerDelegate")
)]
pub struct AnyNsPageControllerDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsPageControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsPageControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsPageControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsPageControllerDelegate {
    /// An object that conforms to `AppKit.NSPageControllerDelegate` by `value`'s impl of `NsPageControllerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsPageControllerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyNsPageControllerDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSPageControllerDelegate`, which a type conforms to through an adapter: `AnyNsPageControllerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSPageControllerDelegate")
)]
pub trait NsPageControllerDelegate: Sized + 'static {
    optional_requirement!("pageControllerDidEndLiveTransition(_:)" fn page_controller_did_end_live_transition(&self, main: MainThread, page_controller: NsPageController));
    optional_requirement!("pageControllerWillStartLiveTransition(_:)" fn page_controller_will_start_live_transition(&self, main: MainThread, page_controller: NsPageController));
}

/// `AppKit.NSPageController.TransitionStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSPageController.TransitionStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsPageControllerTransitionStyle(pub isize);
