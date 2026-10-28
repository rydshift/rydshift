// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsColorPanel {
    /// Sets `AppKit.NSColorPanel.showsAlpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsAlpha", set))]
    pub fn set_shows_alpha(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSColorPanel.mode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mode"))]
    pub fn mode(&self) -> NsColorPanelMode {
        match self.absent {}
    }

    /// Sets `AppKit.NSColorPanel.mode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mode", set))]
    pub fn set_mode(&self, value: NsColorPanelMode) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSColorPanel.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color"))]
    pub fn color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSColorPanel.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color", set))]
    pub fn set_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSColorPanel.alpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alpha"))]
    pub fn alpha(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSColorPanel.setTarget(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setTarget(_:)"))]
    pub fn set_target(&self, target: Option<&NsObject>) {
        let _ = target;
        match self.absent {}
    }

    /// `AppKit.NSColorPanel.attachColorList(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "attachColorList(_:)"))]
    pub fn attach_color_list(&self, color_list: &NsColorList) {
        let _ = color_list;
        match self.absent {}
    }

    /// `AppKit.NSColorPanel.detachColorList(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "detachColorList(_:)"))]
    pub fn detach_color_list(&self, color_list: &NsColorList) {
        let _ = color_list;
        match self.absent {}
    }

    /// `AppKit.NSColorPanel.maximumLinearExposure`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumLinearExposure", available = "macOS 26.0")
    )]
    pub fn maximum_linear_exposure(&self, since: SinceMacos26_0) -> f64 {
        let _ = since;
        match self.absent {}
    }
}

impl NsColorPanel {
    /// Sets `AppKit.NSColorPanel.maximumLinearExposure`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumLinearExposure", set, available = "macOS 26.0")
    )]
    pub fn set_maximum_linear_exposure(&self, since: SinceMacos26_0, value: f64) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `AppKit.NSColorPanel.colorDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "colorDidChangeNotification")
    )]
    pub fn color_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSColorPanel.init(contentRect:styleMask:backing:defer:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentRect:styleMask:backing:defer:)")
    )]
    pub fn with_content_rect_style_mask_backing_defer(
        main: MainThread,
        content_rect: CgRect,
        style: &NsWindowStyleMask,
        backing_store_type: NsWindowBackingStoreType,
        flag: bool,
    ) -> NsColorPanel {
        let _ = (content_rect, style, backing_store_type, flag);
        main.never()
    }

    /// `AppKit.NSColorPanel.init(contentRect:styleMask:backing:defer:screen:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentRect:styleMask:backing:defer:screen:)")
    )]
    pub fn with_content_rect_style_mask_backing_defer_screen(
        main: MainThread,
        content_rect: CgRect,
        style: &NsWindowStyleMask,
        backing_store_type: NsWindowBackingStoreType,
        flag: bool,
        screen: Option<&NsScreen>,
    ) -> NsColorPanel {
        let _ = (content_rect, style, backing_store_type, flag, screen);
        main.never()
    }

    /// `AppKit.NSColorPanel.init(contentViewController:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentViewController:)"))]
    pub fn with_content_view_controller(
        main: MainThread,
        content_view_controller: &NsViewController,
    ) -> NsColorPanel {
        let _ = content_view_controller;
        main.never()
    }

    /// `AppKit.NSColorPanel.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsColorPanel {
        main.never()
    }
}

/// `AppKit.NSColorPanel.Mode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSColorPanel.Mode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsColorPanelMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "gray"))]
    Gray,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "RGB"))]
    Rgb,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "CMYK"))]
    Cmyk,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "HSB"))]
    Hsb,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "customPalette"))]
    CustomPalette,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "colorList"))]
    ColorList,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "wheel"))]
    Wheel,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "crayon"))]
    Crayon,
}

/// `AppKit.NSColorPanel.Options`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSColorPanel.Options")
)]
pub struct NsColorPanelOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsColorPanelOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
