// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSPageLayout.Result"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsPageLayoutResult {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cancelled"))]
    Cancelled,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "changed"))]
    Changed,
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

impl NsPanGestureRecognizer {
    /// `AppKit.NSPanGestureRecognizer.buttonMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonMask"))]
    pub fn button_mask(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSPanGestureRecognizer.buttonMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonMask", set))]
    pub fn set_button_mask(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPanGestureRecognizer.translation(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "translation(in:)"))]
    pub fn translation(&self, view: Option<&NsView>) -> CgPoint {
        let _ = view;
        match self.absent {}
    }

    /// `AppKit.NSPanGestureRecognizer.setTranslation(_:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setTranslation(_:in:)"))]
    pub fn set_translation(&self, translation: CgPoint, view: Option<&NsView>) {
        let _ = (translation, view);
        match self.absent {}
    }

    /// `AppKit.NSPanGestureRecognizer.velocity(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "velocity(in:)"))]
    pub fn velocity(&self, view: Option<&NsView>) -> CgPoint {
        let _ = view;
        match self.absent {}
    }

    /// `AppKit.NSPanGestureRecognizer.numberOfTouchesRequired`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfTouchesRequired"))]
    pub fn number_of_touches_required(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSPanGestureRecognizer.numberOfTouchesRequired`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "numberOfTouchesRequired", set)
    )]
    pub fn set_number_of_touches_required(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPanGestureRecognizer.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsPanGestureRecognizer> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSPanGestureRecognizer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsPanGestureRecognizer {
        main.never()
    }
}

/// `AppKit.NSPanel`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSPanel", main_actor))]
pub struct NsPanel {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsPanel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsPanel {
    /// The value as a `AppKit.NSWindow`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_window(&self) -> NsWindow {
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

    /// The value, where `object` is a `AppKit.NSPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPanel> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPanel) -> bool {
        let _ = other;
        match self.absent {}
    }
}
