// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSImage`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSImage"))]
pub struct NsImage {
    pub(crate) absent: Absent,
}

impl Clone for NsImage {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsImage {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsImage> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsImage) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsImage {
    /// `AppKit.NSImage.init(imageLiteralResourceName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(imageLiteralResourceName:)")
    )]
    pub fn with_image_literal_resource_name(platform: Platform, name: &str) -> NsImage {
        let _ = name;
        platform.never()
    }

    /// `AppKit.NSImage.init(systemSymbolName:accessibilityDescription:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(systemSymbolName:accessibilityDescription:)")
    )]
    pub fn with_system_symbol_name_accessibility_description(
        platform: Platform,
        name: &str,
        description: Option<&str>,
    ) -> Option<NsImage> {
        let _ = (name, description);
        platform.never()
    }

    /// `AppKit.NSImage.init(systemSymbolName:variableValue:accessibilityDescription:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(systemSymbolName:variableValue:accessibilityDescription:)"
        )
    )]
    pub fn with_system_symbol_name_variable_value_accessibility_description(
        platform: Platform,
        name: &str,
        value: f64,
        description: Option<&str>,
    ) -> Option<NsImage> {
        let _ = (name, value, description);
        platform.never()
    }

    /// `AppKit.NSImage.init(symbolName:variableValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(symbolName:variableValue:)")
    )]
    pub fn with_symbol_name_variable_value(
        platform: Platform,
        name: &str,
        value: f64,
    ) -> Option<NsImage> {
        let _ = (name, value);
        platform.never()
    }

    /// `AppKit.NSImage.init(symbolName:bundle:variableValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(symbolName:bundle:variableValue:)")
    )]
    pub fn with_symbol_name_bundle_variable_value(
        platform: Platform,
        name: &str,
        bundle: Option<&Bundle>,
        value: f64,
    ) -> Option<NsImage> {
        let _ = (name, bundle, value);
        platform.never()
    }

    /// `AppKit.NSImage.init(size:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(size:)"))]
    pub fn with_size(platform: Platform, size: CgSize) -> NsImage {
        let _ = size;
        platform.never()
    }

    /// `AppKit.NSImage.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> NsImage {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSImage.init(data:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:)"))]
    pub fn with_data(platform: Platform, data: &[u8]) -> Option<NsImage> {
        let _ = data;
        platform.never()
    }

    /// `AppKit.NSImage.init(contentsOfFile:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentsOfFile:)"))]
    pub fn with_contents_of_file(platform: Platform, file_name: &str) -> Option<NsImage> {
        let _ = file_name;
        platform.never()
    }

    /// `AppKit.NSImage.init(contentsOf:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentsOf:)"))]
    pub fn with_contents_of(platform: Platform, url: &Url) -> Option<NsImage> {
        let _ = url;
        platform.never()
    }
}

impl NsImage {
    /// `AppKit.NSImage.init(byReferencingFile:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(byReferencingFile:)"))]
    pub fn with_by_referencing_file(platform: Platform, file_name: &str) -> Option<NsImage> {
        let _ = file_name;
        platform.never()
    }

    /// `AppKit.NSImage.init(byReferencing:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(byReferencing:)"))]
    pub fn with_by_referencing(platform: Platform, url: &Url) -> NsImage {
        let _ = url;
        platform.never()
    }

    /// `AppKit.NSImage.init(pasteboard:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(pasteboard:)"))]
    pub fn with_pasteboard(platform: Platform, pasteboard: &NsPasteboard) -> Option<NsImage> {
        let _ = pasteboard;
        platform.never()
    }

    /// `AppKit.NSImage.init(dataIgnoringOrientation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(dataIgnoringOrientation:)")
    )]
    pub fn with_data_ignoring_orientation(platform: Platform, data: &[u8]) -> Option<NsImage> {
        let _ = data;
        platform.never()
    }

    /// `AppKit.NSImage.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size"))]
    pub fn size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSImage.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size", set))]
    pub fn set_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImage.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSImage.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImage.usesEPSOnResolutionMismatch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "usesEPSOnResolutionMismatch")
    )]
    pub fn uses_eps_on_resolution_mismatch(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSImage.usesEPSOnResolutionMismatch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "usesEPSOnResolutionMismatch", set)
    )]
    pub fn set_uses_eps_on_resolution_mismatch(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
