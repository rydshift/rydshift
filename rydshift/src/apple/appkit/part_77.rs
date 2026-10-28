// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsBox {
    /// `AppKit.NSBox.boxType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "boxType"))]
    pub fn box_type(&self) -> NsBoxBoxType {
        match self.absent {}
    }

    /// Sets `AppKit.NSBox.boxType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "boxType", set))]
    pub fn set_box_type(&self, value: NsBoxBoxType) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBox.titlePosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titlePosition"))]
    pub fn title_position(&self) -> NsBoxTitlePosition {
        match self.absent {}
    }

    /// Sets `AppKit.NSBox.titlePosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titlePosition", set))]
    pub fn set_title_position(&self, value: NsBoxTitlePosition) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBox.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSBox.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBox.titleFont`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titleFont"))]
    pub fn title_font(&self) -> NsFont {
        match self.absent {}
    }

    /// Sets `AppKit.NSBox.titleFont`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titleFont", set))]
    pub fn set_title_font(&self, value: &NsFont) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBox.borderRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "borderRect"))]
    pub fn border_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSBox.titleRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titleRect"))]
    pub fn title_rect(&self) -> CgRect {
        match self.absent {}
    }
}

impl NsBox {
    /// `AppKit.NSBox.contentViewMargins`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentViewMargins"))]
    pub fn content_view_margins(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSBox.contentViewMargins`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentViewMargins", set))]
    pub fn set_content_view_margins(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBox.sizeToFit()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sizeToFit()"))]
    pub fn size_to_fit(&self) {
        match self.absent {}
    }

    /// `AppKit.NSBox.setFrameFromContentFrame(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setFrameFromContentFrame(_:)")
    )]
    pub fn set_frame_from_content_frame(&self, content_frame: CgRect) {
        let _ = content_frame;
        match self.absent {}
    }

    /// `AppKit.NSBox.contentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentView"))]
    pub fn content_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSBox.contentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentView", set))]
    pub fn set_content_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBox.isTransparent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTransparent"))]
    pub fn is_transparent(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSBox.isTransparent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTransparent", set))]
    pub fn set_is_transparent(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBox.borderWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "borderWidth"))]
    pub fn border_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSBox.borderWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "borderWidth", set))]
    pub fn set_border_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl NsBox {
    /// `AppKit.NSBox.cornerRadius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cornerRadius"))]
    pub fn corner_radius(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSBox.cornerRadius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cornerRadius", set))]
    pub fn set_corner_radius(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBox.borderColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "borderColor"))]
    pub fn border_color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSBox.borderColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "borderColor", set))]
    pub fn set_border_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBox.fillColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fillColor"))]
    pub fn fill_color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSBox.fillColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fillColor", set))]
    pub fn set_fill_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBox.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsBox {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSBox.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsBox> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSBox.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsBox {
        main.never()
    }
}

/// `AppKit.NSBox.BoxType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSBox.BoxType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsBoxBoxType(pub usize);

impl NsBoxBoxType {
    /// `AppKit.NSBox.BoxType.primary`.
    pub const PRIMARY: NsBoxBoxType = NsBoxBoxType(0);

    /// `AppKit.NSBox.BoxType.separator`.
    pub const SEPARATOR: NsBoxBoxType = NsBoxBoxType(2);

    /// `AppKit.NSBox.BoxType.custom`.
    pub const CUSTOM: NsBoxBoxType = NsBoxBoxType(4);
}
