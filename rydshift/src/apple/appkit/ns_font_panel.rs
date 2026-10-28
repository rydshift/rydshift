// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSFontPanel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSFontPanel", main_actor)
)]
pub struct NsFontPanel {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsFontPanel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsFontPanel {
    /// The value as a `AppKit.NSPanel`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_panel(&self) -> NsPanel {
        match self.absent {}
    }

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

    /// The value, where `object` is a `AppKit.NSFontPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsFontPanel> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsFontPanel) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsFontPanel {
    /// `AppKit.NSFontPanel.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(main: MainThread) -> NsFontPanel {
        main.never()
    }

    /// `AppKit.NSFontPanel.sharedFontPanelExists`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sharedFontPanelExists")
    )]
    pub fn shared_font_panel_exists(main: MainThread) -> bool {
        main.never()
    }

    /// `AppKit.NSFontPanel.accessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryView"))]
    pub fn accessory_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSFontPanel.accessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryView", set))]
    pub fn set_accessory_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSFontPanel.setPanelFont(_:isMultiple:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setPanelFont(_:isMultiple:)"))]
    pub fn set_panel_font(&self, font_obj: &NsFont, flag: bool) {
        let _ = (font_obj, flag);
        match self.absent {}
    }

    /// `AppKit.NSFontPanel.convert(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:)"))]
    pub fn convert(&self, font_obj: &NsFont) -> NsFont {
        let _ = font_obj;
        match self.absent {}
    }

    /// `AppKit.NSFontPanel.worksWhenModal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "worksWhenModal"))]
    pub fn works_when_modal(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSFontPanel.worksWhenModal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "worksWhenModal", set))]
    pub fn set_works_when_modal(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSFontPanel.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSFontPanel.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsFontPanel {
    /// `AppKit.NSFontPanel.reloadDefaultFontFamilies()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadDefaultFontFamilies()"))]
    pub fn reload_default_font_families(&self) {
        match self.absent {}
    }

    /// `AppKit.NSFontPanel.init(contentRect:styleMask:backing:defer:)`.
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
    ) -> NsFontPanel {
        let _ = (content_rect, style, backing_store_type, flag);
        main.never()
    }

    /// `AppKit.NSFontPanel.init(contentRect:styleMask:backing:defer:screen:)`.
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
    ) -> NsFontPanel {
        let _ = (content_rect, style, backing_store_type, flag, screen);
        main.never()
    }

    /// `AppKit.NSFontPanel.init(contentViewController:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentViewController:)"))]
    pub fn with_content_view_controller(
        main: MainThread,
        content_view_controller: &NsViewController,
    ) -> NsFontPanel {
        let _ = content_view_controller;
        main.never()
    }

    /// `AppKit.NSFontPanel.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsFontPanel {
        main.never()
    }
}

/// `AppKit.NSFontPanel.ModeMask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSFontPanel.ModeMask", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsFontPanelModeMask(pub usize);

impl std::ops::BitOr for NsFontPanelModeMask {
    type Output = NsFontPanelModeMask;

    fn bitor(self, other: NsFontPanelModeMask) -> NsFontPanelModeMask {
        NsFontPanelModeMask(self.0 | other.0)
    }
}
