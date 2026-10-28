// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsImageView {
    /// `AppKit.NSImageView.init(image:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(image:)"))]
    pub fn with_image(main: MainThread, image: &NsImage) -> NsImageView {
        let _ = image;
        main.never()
    }

    /// `AppKit.NSImageView.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageView.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageView.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable"))]
    pub fn is_editable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageView.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable", set))]
    pub fn set_is_editable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageView.imageAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageAlignment"))]
    pub fn image_alignment(&self) -> NsImageAlignment {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageView.imageAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageAlignment", set))]
    pub fn set_image_alignment(&self, value: NsImageAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageView.imageScaling`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageScaling"))]
    pub fn image_scaling(&self) -> NsImageScaling {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageView.imageScaling`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageScaling", set))]
    pub fn set_image_scaling(&self, value: NsImageScaling) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageView.imageFrameStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageFrameStyle"))]
    pub fn image_frame_style(&self) -> NsImageViewFrameStyle {
        match self.absent {}
    }
}

impl NsImageView {
    /// Sets `AppKit.NSImageView.imageFrameStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageFrameStyle", set))]
    pub fn set_image_frame_style(&self, value: NsImageViewFrameStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageView.symbolConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "symbolConfiguration"))]
    pub fn symbol_configuration(&self) -> Option<NsImageSymbolConfiguration> {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageView.symbolConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "symbolConfiguration", set))]
    pub fn set_symbol_configuration(&self, value: Option<&NsImageSymbolConfiguration>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageView.contentTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentTintColor"))]
    pub fn content_tint_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageView.contentTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentTintColor", set))]
    pub fn set_content_tint_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageView.animates`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animates"))]
    pub fn animates(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageView.animates`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animates", set))]
    pub fn set_animates(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageView.allowsCutCopyPaste`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsCutCopyPaste"))]
    pub fn allows_cut_copy_paste(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageView.allowsCutCopyPaste`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsCutCopyPaste", set))]
    pub fn set_allows_cut_copy_paste(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageView.defaultPreferredImageDynamicRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultPreferredImageDynamicRange")
    )]
    pub fn default_preferred_image_dynamic_range(main: MainThread) -> NsImageDynamicRange {
        main.never()
    }
}

impl NsImageView {
    /// Sets `AppKit.NSImageView.defaultPreferredImageDynamicRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultPreferredImageDynamicRange", set)
    )]
    pub fn set_default_preferred_image_dynamic_range(main: MainThread, value: NsImageDynamicRange) {
        let _ = value;
        main.never()
    }

    /// `AppKit.NSImageView.preferredImageDynamicRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredImageDynamicRange")
    )]
    pub fn preferred_image_dynamic_range(&self) -> NsImageDynamicRange {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageView.preferredImageDynamicRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredImageDynamicRange", set)
    )]
    pub fn set_preferred_image_dynamic_range(&self, value: NsImageDynamicRange) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageView.imageDynamicRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageDynamicRange"))]
    pub fn image_dynamic_range(&self) -> NsImageDynamicRange {
        match self.absent {}
    }

    /// `AppKit.NSImageView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsImageView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSImageView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsImageView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSImageView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsImageView {
        main.never()
    }

    /// `AppKit.NSImageView.accessibilityLabel()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLabel()"))]
    pub fn accessibility_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSImageView.validateMenuItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "validateMenuItem(_:)"))]
    pub fn validate_menu_item(&self, menu_item: &NsMenuItem) -> bool {
        let _ = menu_item;
        match self.absent {}
    }
}
