// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsFont {
    /// `AppKit.NSFont.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsFont> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSFont.printer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printer"))]
    pub fn printer(&self) -> NsFont {
        match self.absent {}
    }

    /// `AppKit.NSFont.screen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "screen"))]
    pub fn screen(&self) -> NsFont {
        match self.absent {}
    }

    /// `AppKit.NSFont.screenFont(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "screenFont(with:)"))]
    pub fn screen_font(&self, rendering_mode: NsFontRenderingMode) -> NsFont {
        let _ = rendering_mode;
        match self.absent {}
    }

    /// `AppKit.NSFont.renderingMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "renderingMode"))]
    pub fn rendering_mode(&self) -> NsFontRenderingMode {
        match self.absent {}
    }

    /// `AppKit.NSFont.antialiasThresholdChangedNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "antialiasThresholdChangedNotification")
    )]
    pub fn antialias_threshold_changed_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSFont.fontSetChangedNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fontSetChangedNotification")
    )]
    pub fn font_set_changed_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSFont.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsFont {
        platform.never()
    }

    /// `AppKit.NSFont.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSFont.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `AppKit.NSFontAction`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSFontAction"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsFontAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "noFontChangeAction"))]
    NoFontChangeAction,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "viaPanelFontAction"))]
    ViaPanelFontAction,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "addTraitFontAction"))]
    AddTraitFontAction,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sizeUpFontAction"))]
    SizeUpFontAction,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sizeDownFontAction"))]
    SizeDownFontAction,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "heavierFontAction"))]
    HeavierFontAction,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "lighterFontAction"))]
    LighterFontAction,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "removeTraitFontAction"))]
    RemoveTraitFontAction,
}

/// `AppKit.NSFontAssetRequest`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSFontAssetRequest"))]
pub struct NsFontAssetRequest {
    pub(crate) absent: Absent,
}

impl Clone for NsFontAssetRequest {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFontAssetRequest {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSFontAssetRequest`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsFontAssetRequest> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsFontAssetRequest) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsFontAssetRequest {
    /// `AppKit.NSFontAssetRequest.init(fontDescriptors:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(fontDescriptors:options:)")
    )]
    pub fn with_font_descriptors_options(
        platform: Platform,
        font_descriptors: &[&NsFontDescriptor],
        options: &NsFontAssetRequestOptions,
    ) -> NsFontAssetRequest {
        let _ = (font_descriptors, options);
        platform.never()
    }

    /// `AppKit.NSFontAssetRequest.downloadedFontDescriptors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "downloadedFontDescriptors"))]
    pub fn downloaded_font_descriptors(&self) -> Vec<NsFontDescriptor> {
        match self.absent {}
    }

    /// `AppKit.NSFontAssetRequest.progress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "progress"))]
    pub fn progress(&self) -> Progress {
        match self.absent {}
    }
}

/// `AppKit.NSFontAssetRequest.Options`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSFontAssetRequest.Options")
)]
pub struct NsFontAssetRequestOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsFontAssetRequestOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFontAssetRequestOptions {
    /// `AppKit.NSFontAssetRequest.Options.usesStandardUI`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "usesStandardUI"))]
    pub fn uses_standard_ui(platform: Platform) -> NsFontAssetRequestOptions {
        platform.never()
    }
}

/// `AppKit.NSFontCollection`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSFontCollection"))]
pub struct NsFontCollection {
    pub(crate) absent: Absent,
}

impl Clone for NsFontCollection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFontCollection {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSFontCollection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsFontCollection> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsFontCollection) -> bool {
        let _ = other;
        match self.absent {}
    }
}
