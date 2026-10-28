// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsColorPanelOptions {
    /// `AppKit.NSColorPanel.Options.grayModeMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "grayModeMask", main_actor)
    )]
    pub fn gray_mode_mask(main: MainThread) -> NsColorPanelOptions {
        main.never()
    }

    /// `AppKit.NSColorPanel.Options.rgbModeMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "rgbModeMask", main_actor)
    )]
    pub fn rgb_mode_mask(main: MainThread) -> NsColorPanelOptions {
        main.never()
    }

    /// `AppKit.NSColorPanel.Options.cmykModeMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "cmykModeMask", main_actor)
    )]
    pub fn cmyk_mode_mask(main: MainThread) -> NsColorPanelOptions {
        main.never()
    }

    /// `AppKit.NSColorPanel.Options.hsbModeMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "hsbModeMask", main_actor)
    )]
    pub fn hsb_mode_mask(main: MainThread) -> NsColorPanelOptions {
        main.never()
    }

    /// `AppKit.NSColorPanel.Options.customPaletteModeMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "customPaletteModeMask", main_actor)
    )]
    pub fn custom_palette_mode_mask(main: MainThread) -> NsColorPanelOptions {
        main.never()
    }

    /// `AppKit.NSColorPanel.Options.colorListModeMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "colorListModeMask", main_actor)
    )]
    pub fn color_list_mode_mask(main: MainThread) -> NsColorPanelOptions {
        main.never()
    }

    /// `AppKit.NSColorPanel.Options.wheelModeMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "wheelModeMask", main_actor)
    )]
    pub fn wheel_mode_mask(main: MainThread) -> NsColorPanelOptions {
        main.never()
    }

    /// `AppKit.NSColorPanel.Options.crayonModeMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "crayonModeMask", main_actor)
    )]
    pub fn crayon_mode_mask(main: MainThread) -> NsColorPanelOptions {
        main.never()
    }

    /// `AppKit.NSColorPanel.Options.allModesMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allModesMask", main_actor)
    )]
    pub fn all_modes_mask(main: MainThread) -> NsColorPanelOptions {
        main.never()
    }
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

    /// `AppKit.NSColorPicker.provideNewButtonImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "provideNewButtonImage"))]
    pub fn provide_new_button_image(&self) -> NsImage {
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

    /// `AppKit.NSColorPicker.buttonToolTip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonToolTip"))]
    pub fn button_tool_tip(&self) -> String {
        match self.absent {}
    }

    /// `AppKit.NSColorPicker.minContentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minContentSize"))]
    pub fn min_content_size(&self) -> CgSize {
        match self.absent {}
    }
}
