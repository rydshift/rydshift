// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsColorPicker {
    /// `AppKit.NSColorPicker.init(pickerMask:colorPanel:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(pickerMask:colorPanel:)", main_actor)
    )]
    pub fn with_picker_mask_color_panel(
        main: MainThread,
        mask: isize,
        owning_color_panel: &NsColorPanel,
    ) -> Option<NsColorPicker> {
        let _ = (mask, owning_color_panel);
        main.never()
    }

    /// `AppKit.NSColorPicker.colorPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorPanel"))]
    pub fn color_panel(&self) -> NsColorPanel {
        match self.absent {}
    }

    /// `AppKit.NSColorPicker.insertNewButtonImage(_:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertNewButtonImage(_:in:)", main_actor)
    )]
    pub fn insert_new_button_image(
        &self,
        main: MainThread,
        new_button_image: &NsImage,
        button_cell: &NsButtonCell,
    ) {
        let _ = (new_button_image, button_cell);
        main.never()
    }

    /// `AppKit.NSColorPicker.viewSizeChanged(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "viewSizeChanged(_:)", main_actor)
    )]
    pub fn view_size_changed(&self, main: MainThread, sender: Option<&NsObject>) {
        let _ = sender;
        main.never()
    }

    /// `AppKit.NSColorPicker.attachColorList(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "attachColorList(_:)", main_actor)
    )]
    pub fn attach_color_list(&self, main: MainThread, color_list: &NsColorList) {
        let _ = color_list;
        main.never()
    }

    /// `AppKit.NSColorPicker.detachColorList(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "detachColorList(_:)", main_actor)
    )]
    pub fn detach_color_list(&self, main: MainThread, color_list: &NsColorList) {
        let _ = color_list;
        main.never()
    }

    /// `AppKit.NSColorPicker.setMode(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setMode(_:)", main_actor))]
    pub fn set_mode(&self, main: MainThread, mode: NsColorPanelMode) {
        let _ = mode;
        main.never()
    }

    /// `AppKit.NSColorPicker.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsColorPicker {
        platform.never()
    }

    /// `AppKit.NSColorPicker.alphaControlAddedOrRemoved(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "alphaControlAddedOrRemoved(_:)", main_actor)
    )]
    pub fn alpha_control_added_or_removed(&self, main: MainThread, sender: Option<&NsObject>) {
        let _ = sender;
        main.never()
    }
}

/// `AppKit.NSColorPickerTouchBarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSColorPickerTouchBarItem", main_actor)
)]
pub struct NsColorPickerTouchBarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsColorPickerTouchBarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsColorPickerTouchBarItem {
    /// The value as a `AppKit.NSTouchBarItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_touch_bar_item(&self) -> NsTouchBarItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSColorPickerTouchBarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsColorPickerTouchBarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsColorPickerTouchBarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsColorPickerTouchBarItem {
    /// `AppKit.NSColorPickerTouchBarItem.colorPicker(withIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "colorPicker(withIdentifier:)")
    )]
    pub fn color_picker_with_identifier(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
    ) -> NsColorPickerTouchBarItem {
        let _ = identifier;
        main.never()
    }

    /// `AppKit.NSColorPickerTouchBarItem.textColorPicker(withIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "textColorPicker(withIdentifier:)")
    )]
    pub fn text_color_picker(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
    ) -> NsColorPickerTouchBarItem {
        let _ = identifier;
        main.never()
    }

    /// `AppKit.NSColorPickerTouchBarItem.strokeColorPicker(withIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "strokeColorPicker(withIdentifier:)")
    )]
    pub fn stroke_color_picker(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
    ) -> NsColorPickerTouchBarItem {
        let _ = identifier;
        main.never()
    }

    /// `AppKit.NSColorPickerTouchBarItem.colorPicker(withIdentifier:buttonImage:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "colorPicker(withIdentifier:buttonImage:)")
    )]
    pub fn color_picker_with_identifier_button_image(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
        image: &NsImage,
    ) -> NsColorPickerTouchBarItem {
        let _ = (identifier, image);
        main.never()
    }

    /// `AppKit.NSColorPickerTouchBarItem.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color"))]
    pub fn color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSColorPickerTouchBarItem.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color", set))]
    pub fn set_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSColorPickerTouchBarItem.showsAlpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsAlpha"))]
    pub fn shows_alpha(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSColorPickerTouchBarItem.showsAlpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsAlpha", set))]
    pub fn set_shows_alpha(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSColorPickerTouchBarItem.allowedColorSpaces`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedColorSpaces"))]
    pub fn allowed_color_spaces(&self) -> Option<Vec<NsColorSpace>> {
        match self.absent {}
    }

    /// Sets `AppKit.NSColorPickerTouchBarItem.allowedColorSpaces`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedColorSpaces", set))]
    pub fn set_allowed_color_spaces(&self, value: Option<&[&NsColorSpace]>) {
        let _ = value;
        match self.absent {}
    }
}
