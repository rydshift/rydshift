// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAppearanceName {
    /// `AppKit.NSAppearance.Name.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsAppearanceName {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAppearance.Name.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsAppearanceName {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAppearance.Name.aqua`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "aqua"))]
    pub fn aqua(platform: Platform) -> NsAppearanceName {
        platform.never()
    }

    /// `AppKit.NSAppearance.Name.darkAqua`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "darkAqua"))]
    pub fn dark_aqua(platform: Platform) -> NsAppearanceName {
        platform.never()
    }

    /// `AppKit.NSAppearance.Name.vibrantDark`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "vibrantDark"))]
    pub fn vibrant_dark(platform: Platform) -> NsAppearanceName {
        platform.never()
    }

    /// `AppKit.NSAppearance.Name.vibrantLight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "vibrantLight"))]
    pub fn vibrant_light(platform: Platform) -> NsAppearanceName {
        platform.never()
    }

    /// `AppKit.NSAppearance.Name.accessibilityHighContrastAqua`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityHighContrastAqua")
    )]
    pub fn accessibility_high_contrast_aqua(platform: Platform) -> NsAppearanceName {
        platform.never()
    }

    /// `AppKit.NSAppearance.Name.accessibilityHighContrastDarkAqua`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityHighContrastDarkAqua")
    )]
    pub fn accessibility_high_contrast_dark_aqua(platform: Platform) -> NsAppearanceName {
        platform.never()
    }

    /// `AppKit.NSAppearance.Name.accessibilityHighContrastVibrantLight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityHighContrastVibrantLight")
    )]
    pub fn accessibility_high_contrast_vibrant_light(platform: Platform) -> NsAppearanceName {
        platform.never()
    }

    /// `AppKit.NSAppearance.Name.accessibilityHighContrastVibrantDark`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityHighContrastVibrantDark")
    )]
    pub fn accessibility_high_contrast_vibrant_dark(platform: Platform) -> NsAppearanceName {
        platform.never()
    }
}

/// `AppKit.NSApplication`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSApplication", main_actor)
)]
pub struct NsApplication {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsApplication {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsApplication {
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

    /// The value, where `object` is a `AppKit.NSApplication`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsApplication> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsApplication) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsApplication {
    /// `AppKit.NSApplication.loadApplication()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "loadApplication()"))]
    pub fn load_application(main: MainThread) {
        main.never()
    }

    /// `AppKit.NSApplication.orderedDocuments`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orderedDocuments"))]
    pub fn ordered_documents(&self) -> Vec<NsDocument> {
        match self.absent {}
    }

    /// `AppKit.NSApplication.orderedWindows`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orderedWindows"))]
    pub fn ordered_windows(&self) -> Vec<NsWindow> {
        match self.absent {}
    }

    /// `AppKit.NSApplication.activateContextHelpMode(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "activateContextHelpMode(_:)"))]
    pub fn activate_context_help_mode(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSApplication.showHelp(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "showHelp(_:)"))]
    pub fn show_help(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSApplication.runPageLayout(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "runPageLayout(_:)"))]
    pub fn run_page_layout(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSApplication.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(main: MainThread) -> NsApplication {
        main.never()
    }

    /// `AppKit.NSApplication.hide(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "hide(_:)"))]
    pub fn hide(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSApplication.unhide(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unhide(_:)"))]
    pub fn unhide(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSApplication.unhideWithoutActivation()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unhideWithoutActivation()"))]
    pub fn unhide_without_activation(&self) {
        match self.absent {}
    }
}
