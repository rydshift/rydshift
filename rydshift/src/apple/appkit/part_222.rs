// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsImageRep {
    /// Sets `AppKit.NSImageRep.layoutDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutDirection", set))]
    pub fn set_layout_direction(&self, value: NsImageLayoutDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageRep.canInit(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "canInit(with:)"))]
    pub fn can_init_with_u8(platform: Platform, data: &[u8]) -> bool {
        let _ = data;
        platform.never()
    }

    /// `AppKit.NSImageRep.imageUnfilteredTypes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "imageUnfilteredTypes")
    )]
    pub fn image_unfiltered_types(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `AppKit.NSImageRep.imageTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "imageTypes"))]
    pub fn image_types(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `AppKit.NSImageRep.canInit(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "canInit(with:)"))]
    pub fn can_init_with_ns_pasteboard(platform: Platform, pasteboard: &NsPasteboard) -> bool {
        let _ = pasteboard;
        platform.never()
    }

    /// `AppKit.NSImageRep.imageReps(withContentsOfFile:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "imageReps(withContentsOfFile:)")
    )]
    pub fn image_reps_with_contents_of_file(
        platform: Platform,
        filename: &str,
    ) -> Option<Vec<NsImageRep>> {
        let _ = filename;
        platform.never()
    }

    /// `AppKit.NSImageRep.init(contentsOfFile:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentsOfFile:)"))]
    pub fn with_contents_of_file(platform: Platform, filename: &str) -> Option<NsImageRep> {
        let _ = filename;
        platform.never()
    }

    /// `AppKit.NSImageRep.imageReps(withContentsOf:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "imageReps(withContentsOf:)")
    )]
    pub fn image_reps_with_contents_of(platform: Platform, url: &Url) -> Option<Vec<NsImageRep>> {
        let _ = url;
        platform.never()
    }

    /// `AppKit.NSImageRep.init(contentsOf:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentsOf:)"))]
    pub fn with_contents_of(platform: Platform, url: &Url) -> Option<NsImageRep> {
        let _ = url;
        platform.never()
    }

    /// `AppKit.NSImageRep.imageReps(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "imageReps(with:)"))]
    pub fn image_reps_with(
        platform: Platform,
        pasteboard: &NsPasteboard,
    ) -> Option<Vec<NsImageRep>> {
        let _ = pasteboard;
        platform.never()
    }
}

impl NsImageRep {
    /// `AppKit.NSImageRep.init(pasteboard:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(pasteboard:)"))]
    pub fn with_pasteboard(platform: Platform, pasteboard: &NsPasteboard) -> Option<NsImageRep> {
        let _ = pasteboard;
        platform.never()
    }

    /// `AppKit.NSImageRep.registryDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "registryDidChangeNotification")
    )]
    pub fn registry_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSImageRep.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `AppKit.NSImageRep.HintKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSImageRep.HintKey")
)]
pub struct NsImageRepHintKey {
    pub(crate) absent: Absent,
}

impl Clone for NsImageRepHintKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsImageRepHintKey {
    /// `AppKit.NSImageRep.HintKey.ctm`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ctm"))]
    pub fn ctm(platform: Platform) -> NsImageRepHintKey {
        platform.never()
    }

    /// `AppKit.NSImageRep.HintKey.interpolation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "interpolation"))]
    pub fn interpolation(platform: Platform) -> NsImageRepHintKey {
        platform.never()
    }

    /// `AppKit.NSImageRep.HintKey.userInterfaceLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "userInterfaceLayoutDirection")
    )]
    pub fn user_interface_layout_direction(platform: Platform) -> NsImageRepHintKey {
        platform.never()
    }

    /// `AppKit.NSImageRep.HintKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsImageRepHintKey {
        let _ = raw_value;
        platform.never()
    }
}

/// `AppKit.NSImage.ResizingMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSImage.ResizingMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsImageResizingMode(pub isize);

impl NsImageResizingMode {
    /// `AppKit.NSImage.ResizingMode.tile`.
    pub const TILE: NsImageResizingMode = NsImageResizingMode(1);

    /// `AppKit.NSImage.ResizingMode.stretch`.
    pub const STRETCH: NsImageResizingMode = NsImageResizingMode(0);
}

/// `AppKit.NSImageScaling`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSImageScaling"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsImageScaling(pub usize);

impl NsImageScaling {
    /// `AppKit.NSImageScaling.scaleProportionallyDown`.
    pub const SCALE_PROPORTIONALLY_DOWN: NsImageScaling = NsImageScaling(0);

    /// `AppKit.NSImageScaling.scaleAxesIndependently`.
    pub const SCALE_AXES_INDEPENDENTLY: NsImageScaling = NsImageScaling(1);

    /// `AppKit.NSImageScaling.scaleNone`.
    pub const SCALE_NONE: NsImageScaling = NsImageScaling(2);

    /// `AppKit.NSImageScaling.scaleProportionallyUpOrDown`.
    pub const SCALE_PROPORTIONALLY_UP_OR_DOWN: NsImageScaling = NsImageScaling(3);
}
