// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsColorList {
    /// `AppKit.NSColorList.availableColorLists`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "availableColorLists")
    )]
    pub fn available_color_lists(platform: Platform) -> Vec<NsColorList> {
        platform.never()
    }

    /// `AppKit.NSColorList.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable"))]
    pub fn is_editable(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSColorList.write(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "write(to:)", throws))]
    pub fn write(&self, url: Option<&Url>) -> Result<(), Error> {
        let _ = url;
        match self.absent {}
    }

    /// `AppKit.NSColorList.removeFile()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeFile()"))]
    pub fn remove_file(&self) {
        match self.absent {}
    }

    /// `AppKit.NSColorList.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsColorList> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSColorList.didChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeNotification")
    )]
    pub fn did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSColorList.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsColorList {
        platform.never()
    }

    /// `AppKit.NSColorList.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSColorList.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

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
    pub fn set_picker_mask(main: MainThread, mask: &NsColorPanelOptions) {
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
