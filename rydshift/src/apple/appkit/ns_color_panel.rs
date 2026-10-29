// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSColorPanel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSColorPanel", main_actor)
)]
pub struct NsColorPanel {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsColorPanel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsColorPanel {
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

    /// The value, where `object` is a `AppKit.NSColorPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsColorPanel> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsColorPanel) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsColorPanel {
    /// `AppKit.NSColorPanel.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(main: MainThread) -> NsColorPanel {
        main.never()
    }

    /// `AppKit.NSColorPanel.sharedColorPanelExists`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sharedColorPanelExists")
    )]
    pub fn shared_color_panel_exists(main: MainThread) -> bool {
        main.never()
    }

    /// `AppKit.NSColorPanel.dragColor(_:with:from:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "dragColor(_:with:from:)")
    )]
    pub fn drag_color(
        main: MainThread,
        color: &NsColor,
        event: &NsEvent,
        source_view: &NsView,
    ) -> bool {
        let _ = (color, event, source_view);
        main.never()
    }

    /// `AppKit.NSColorPanel.setPickerMask(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "setPickerMask(_:)"))]
    pub fn set_picker_mask(main: MainThread, mask: NsColorPanelOptions) {
        let _ = mask;
        main.never()
    }

    /// `AppKit.NSColorPanel.setPickerMode(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "setPickerMode(_:)"))]
    pub fn set_picker_mode(main: MainThread, mode: NsColorPanelMode) {
        let _ = mode;
        main.never()
    }

    /// `AppKit.NSColorPanel.accessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryView"))]
    pub fn accessory_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSColorPanel.accessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryView", set))]
    pub fn set_accessory_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSColorPanel.isContinuous`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isContinuous"))]
    pub fn is_continuous(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSColorPanel.isContinuous`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isContinuous", set))]
    pub fn set_is_continuous(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSColorPanel.showsAlpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsAlpha"))]
    pub fn shows_alpha(&self) -> bool {
        match self.absent {}
    }
}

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
