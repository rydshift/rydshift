// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsPanel {
    /// `AppKit.NSPanel.isFloatingPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFloatingPanel"))]
    pub fn is_floating_panel(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPanel.isFloatingPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFloatingPanel", set))]
    pub fn set_is_floating_panel(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPanel.becomesKeyOnlyIfNeeded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "becomesKeyOnlyIfNeeded"))]
    pub fn becomes_key_only_if_needed(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPanel.becomesKeyOnlyIfNeeded`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "becomesKeyOnlyIfNeeded", set)
    )]
    pub fn set_becomes_key_only_if_needed(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPanel.worksWhenModal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "worksWhenModal"))]
    pub fn works_when_modal(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPanel.worksWhenModal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "worksWhenModal", set))]
    pub fn set_works_when_modal(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPanel.init(contentRect:styleMask:backing:defer:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentRect:styleMask:backing:defer:)")
    )]
    pub fn with_content_rect_style_mask_backing_defer(
        main: MainThread,
        content_rect: CgRect,
        style: NsWindowStyleMask,
        backing_store_type: NsWindowBackingStoreType,
        flag: bool,
    ) -> NsPanel {
        let _ = (content_rect, style, backing_store_type, flag);
        main.never()
    }

    /// `AppKit.NSPanel.init(contentRect:styleMask:backing:defer:screen:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentRect:styleMask:backing:defer:screen:)")
    )]
    pub fn with_content_rect_style_mask_backing_defer_screen(
        main: MainThread,
        content_rect: CgRect,
        style: NsWindowStyleMask,
        backing_store_type: NsWindowBackingStoreType,
        flag: bool,
        screen: Option<&NsScreen>,
    ) -> NsPanel {
        let _ = (content_rect, style, backing_store_type, flag, screen);
        main.never()
    }

    /// `AppKit.NSPanel.init(contentViewController:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentViewController:)"))]
    pub fn with_content_view_controller(
        main: MainThread,
        content_view_controller: &NsViewController,
    ) -> NsPanel {
        let _ = content_view_controller;
        main.never()
    }

    /// `AppKit.NSPanel.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsPanel {
        main.never()
    }
}
