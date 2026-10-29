// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSPageControllerDelegate`, which a type conforms to through an adapter: `AnyNsPageControllerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSPageControllerDelegate")
)]
pub trait NsPageControllerDelegate: Sized + 'static {
    /// `AppKit.NSPageControllerDelegate.pageControllerDidEndLiveTransition(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "pageControllerDidEndLiveTransition(_:)")
    )]
    fn page_controller_did_end_live_transition(
        &self,
        main: MainThread,
        page_controller: NsPageController,
    ) {
        let _ = page_controller;
        main.never()
    }

    /// `AppKit.NSPageControllerDelegate.pageControllerWillStartLiveTransition(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "pageControllerWillStartLiveTransition(_:)")
    )]
    fn page_controller_will_start_live_transition(
        &self,
        main: MainThread,
        page_controller: NsPageController,
    ) {
        let _ = page_controller;
        main.never()
    }
}

/// `AppKit.NSPageController.TransitionStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSPageController.TransitionStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsPageControllerTransitionStyle(pub isize);

impl NsPageControllerTransitionStyle {
    /// `AppKit.NSPageController.TransitionStyle.stackHistory`.
    pub const STACK_HISTORY: NsPageControllerTransitionStyle = NsPageControllerTransitionStyle(0);

    /// `AppKit.NSPageController.TransitionStyle.stackBook`.
    pub const STACK_BOOK: NsPageControllerTransitionStyle = NsPageControllerTransitionStyle(1);

    /// `AppKit.NSPageController.TransitionStyle.horizontalStrip`.
    pub const HORIZONTAL_STRIP: NsPageControllerTransitionStyle =
        NsPageControllerTransitionStyle(2);
}

/// `AppKit.NSPageLayout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSPageLayout", main_actor)
)]
pub struct NsPageLayout {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsPageLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsPageLayout {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPageLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPageLayout> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPageLayout) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPageLayout {
    /// `AppKit.NSPageLayout.addAccessoryController(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addAccessoryController(_:)"))]
    pub fn add_accessory_controller(&self, accessory_controller: &NsViewController) {
        let _ = accessory_controller;
        match self.absent {}
    }

    /// `AppKit.NSPageLayout.removeAccessoryController(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeAccessoryController(_:)")
    )]
    pub fn remove_accessory_controller(&self, accessory_controller: &NsViewController) {
        let _ = accessory_controller;
        match self.absent {}
    }

    /// `AppKit.NSPageLayout.accessoryControllers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryControllers"))]
    pub fn accessory_controllers(&self) -> Vec<NsViewController> {
        match self.absent {}
    }

    /// `AppKit.NSPageLayout.runModal(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "runModal(with:)"))]
    pub fn run_modal_with(&self, print_info: &NsPrintInfo) -> isize {
        let _ = print_info;
        match self.absent {}
    }

    /// `AppKit.NSPageLayout.runModal()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "runModal()"))]
    pub fn run_modal(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSPageLayout.printInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printInfo"))]
    pub fn print_info(&self) -> Option<NsPrintInfo> {
        match self.absent {}
    }

    /// `AppKit.NSPageLayout.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsPageLayout {
        main.never()
    }
}

/// `AppKit.NSPageLayout.Result`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSPageLayout.Result"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsPageLayoutResult(pub isize);

impl NsPageLayoutResult {
    /// `AppKit.NSPageLayout.Result.cancelled`.
    pub const CANCELLED: NsPageLayoutResult = NsPageLayoutResult(0);

    /// `AppKit.NSPageLayout.Result.changed`.
    pub const CHANGED: NsPageLayoutResult = NsPageLayoutResult(1);
}

/// `AppKit.NSPanGestureRecognizer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSPanGestureRecognizer", main_actor)
)]
pub struct NsPanGestureRecognizer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsPanGestureRecognizer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsPanGestureRecognizer {
    /// The value as a `AppKit.NSGestureRecognizer`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_gesture_recognizer(&self) -> NsGestureRecognizer {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPanGestureRecognizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPanGestureRecognizer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPanGestureRecognizer) -> bool {
        let _ = other;
        match self.absent {}
    }
}
