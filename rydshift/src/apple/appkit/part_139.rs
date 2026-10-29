// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
        style: NsWindowStyleMask,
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
        style: NsWindowStyleMask,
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
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSColorPanel.Mode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsColorPanelMode(pub isize);

impl NsColorPanelMode {
    /// `AppKit.NSColorPanel.Mode.none`.
    pub const NONE: NsColorPanelMode = NsColorPanelMode(-1);

    /// `AppKit.NSColorPanel.Mode.gray`.
    pub const GRAY: NsColorPanelMode = NsColorPanelMode(0);

    /// `AppKit.NSColorPanel.Mode.RGB`.
    pub const RGB: NsColorPanelMode = NsColorPanelMode(1);

    /// `AppKit.NSColorPanel.Mode.CMYK`.
    pub const CMYK: NsColorPanelMode = NsColorPanelMode(2);

    /// `AppKit.NSColorPanel.Mode.HSB`.
    pub const HSB: NsColorPanelMode = NsColorPanelMode(3);

    /// `AppKit.NSColorPanel.Mode.customPalette`.
    pub const CUSTOM_PALETTE: NsColorPanelMode = NsColorPanelMode(4);

    /// `AppKit.NSColorPanel.Mode.colorList`.
    pub const COLOR_LIST: NsColorPanelMode = NsColorPanelMode(5);

    /// `AppKit.NSColorPanel.Mode.wheel`.
    pub const WHEEL: NsColorPanelMode = NsColorPanelMode(6);

    /// `AppKit.NSColorPanel.Mode.crayon`.
    pub const CRAYON: NsColorPanelMode = NsColorPanelMode(7);
}

/// `AppKit.NSColorPanel.Options`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSColorPanel.Options", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsColorPanelOptions(pub usize);

impl std::ops::BitOr for NsColorPanelOptions {
    type Output = NsColorPanelOptions;

    fn bitor(self, other: NsColorPanelOptions) -> NsColorPanelOptions {
        NsColorPanelOptions(self.0 | other.0)
    }
}

impl NsColorPanelOptions {
    /// `AppKit.NSColorPanel.Options.grayModeMask`.
    pub const GRAY_MODE_MASK: NsColorPanelOptions = NsColorPanelOptions(1);

    /// `AppKit.NSColorPanel.Options.rgbModeMask`.
    pub const RGB_MODE_MASK: NsColorPanelOptions = NsColorPanelOptions(2);

    /// `AppKit.NSColorPanel.Options.cmykModeMask`.
    pub const CMYK_MODE_MASK: NsColorPanelOptions = NsColorPanelOptions(4);

    /// `AppKit.NSColorPanel.Options.hsbModeMask`.
    pub const HSB_MODE_MASK: NsColorPanelOptions = NsColorPanelOptions(8);

    /// `AppKit.NSColorPanel.Options.customPaletteModeMask`.
    pub const CUSTOM_PALETTE_MODE_MASK: NsColorPanelOptions = NsColorPanelOptions(16);

    /// `AppKit.NSColorPanel.Options.colorListModeMask`.
    pub const COLOR_LIST_MODE_MASK: NsColorPanelOptions = NsColorPanelOptions(32);

    /// `AppKit.NSColorPanel.Options.wheelModeMask`.
    pub const WHEEL_MODE_MASK: NsColorPanelOptions = NsColorPanelOptions(64);

    /// `AppKit.NSColorPanel.Options.crayonModeMask`.
    pub const CRAYON_MODE_MASK: NsColorPanelOptions = NsColorPanelOptions(128);

    /// `AppKit.NSColorPanel.Options.allModesMask`.
    pub const ALL_MODES_MASK: NsColorPanelOptions = NsColorPanelOptions(65535);
}

/// `AppKit.NSColorPicker`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSColorPicker"))]
pub struct NsColorPicker {
    pub(crate) absent: Absent,
}

impl Clone for NsColorPicker {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsColorPicker {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSColorPicker`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsColorPicker> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsColorPicker) -> bool {
        let _ = other;
        match self.absent {}
    }
}
