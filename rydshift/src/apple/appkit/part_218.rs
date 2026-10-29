// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsImage {
    /// Sets `AppKit.NSImage.accessibilityDescription`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityDescription", set)
    )]
    pub fn set_accessibility_description(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImage.init(cgImage:size:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgImage:size:)"))]
    pub fn with_cg_image_size(platform: Platform, cg_image: &CgImage, size: CgSize) -> NsImage {
        let _ = (cg_image, size);
        platform.never()
    }

    /// `AppKit.NSImage.recommendedLayerContentsScale(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "recommendedLayerContentsScale(_:)")
    )]
    pub fn recommended_layer_contents_scale(&self, preferred_contents_scale: f64) -> f64 {
        let _ = preferred_contents_scale;
        match self.absent {}
    }

    /// `AppKit.NSImage.capInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "capInsets"))]
    pub fn cap_insets(&self) -> NsEdgeInsets {
        match self.absent {}
    }

    /// Sets `AppKit.NSImage.capInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "capInsets", set))]
    pub fn set_cap_insets(&self, value: NsEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImage.resizingMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resizingMode"))]
    pub fn resizing_mode(&self) -> NsImageResizingMode {
        match self.absent {}
    }

    /// Sets `AppKit.NSImage.resizingMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resizingMode", set))]
    pub fn set_resizing_mode(&self, value: NsImageResizingMode) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImage.withSymbolConfiguration(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withSymbolConfiguration(_:)"))]
    pub fn with_symbol_configuration(
        &self,
        configuration: &NsImageSymbolConfiguration,
    ) -> Option<NsImage> {
        let _ = configuration;
        match self.absent {}
    }

    /// `AppKit.NSImage.symbolConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "symbolConfiguration"))]
    pub fn symbol_configuration(&self) -> NsImageSymbolConfiguration {
        match self.absent {}
    }

    /// `AppKit.NSImage.withLocale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withLocale(_:)"))]
    pub fn with_locale(&self, locale: Option<&Locale>) -> NsImage {
        let _ = locale;
        match self.absent {}
    }
}

impl NsImage {
    /// `AppKit.NSImage.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Option<Locale> {
        match self.absent {}
    }

    /// `AppKit.NSImage.init(pasteboardPropertyList:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(pasteboardPropertyList:ofType:)")
    )]
    pub fn with_pasteboard_property_list_of_type(
        platform: Platform,
        property_list: &NsObject,
        type_: &NsPasteboardPasteboardType,
    ) -> Option<NsImage> {
        let _ = (property_list, type_);
        platform.never()
    }

    /// `AppKit.NSImage.addTemplateName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "addTemplateName"))]
    pub fn add_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.bluetoothTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "bluetoothTemplateName")
    )]
    pub fn bluetooth_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.bonjourName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bonjourName"))]
    pub fn bonjour_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.bookmarksTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "bookmarksTemplateName")
    )]
    pub fn bookmarks_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.cautionName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cautionName"))]
    pub fn caution_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.computerName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "computerName"))]
    pub fn computer_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.enterFullScreenTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "enterFullScreenTemplateName")
    )]
    pub fn enter_full_screen_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.exitFullScreenTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "exitFullScreenTemplateName")
    )]
    pub fn exit_full_screen_template_name(platform: Platform) -> String {
        platform.never()
    }
}

impl NsImage {
    /// `AppKit.NSImage.folderName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "folderName"))]
    pub fn folder_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.folderBurnableName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "folderBurnableName"))]
    pub fn folder_burnable_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.folderSmartName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "folderSmartName"))]
    pub fn folder_smart_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.followLinkFreestandingTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "followLinkFreestandingTemplateName")
    )]
    pub fn follow_link_freestanding_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.homeTemplateName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "homeTemplateName"))]
    pub fn home_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.iChatTheaterTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "iChatTheaterTemplateName")
    )]
    pub fn i_chat_theater_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.lockLockedTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "lockLockedTemplateName")
    )]
    pub fn lock_locked_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.lockUnlockedTemplateName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "lockUnlockedTemplateName")
    )]
    pub fn lock_unlocked_template_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.networkName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "networkName"))]
    pub fn network_name(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSImage.pathTemplateName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pathTemplateName"))]
    pub fn path_template_name(platform: Platform) -> String {
        platform.never()
    }
}
