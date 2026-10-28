// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsUserDefaultsController {
    /// `AppKit.NSUserDefaultsController.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(platform: Platform) -> NsUserDefaultsController {
        platform.never()
    }

    /// `AppKit.NSUserDefaultsController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsUserDefaultsController> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSUserDefaultsController.defaults`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaults"))]
    pub fn defaults(&self) -> UserDefaults {
        match self.absent {}
    }

    /// `AppKit.NSUserDefaultsController.appliesImmediately`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appliesImmediately"))]
    pub fn applies_immediately(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSUserDefaultsController.appliesImmediately`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appliesImmediately", set))]
    pub fn set_applies_immediately(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSUserDefaultsController.hasUnappliedChanges`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasUnappliedChanges"))]
    pub fn has_unapplied_changes(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSUserDefaultsController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsUserDefaultsController {
        platform.never()
    }
}

/// `AppKit.NSUserInterfaceCompressionOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSUserInterfaceCompressionOptions")
)]
pub struct NsUserInterfaceCompressionOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsUserInterfaceCompressionOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsUserInterfaceCompressionOptions {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSUserInterfaceCompressionOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsUserInterfaceCompressionOptions> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsUserInterfaceCompressionOptions) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsUserInterfaceCompressionOptions {
    /// `AppKit.NSUserInterfaceCompressionOptions.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsUserInterfaceCompressionOptions {
        platform.never()
    }

    /// `AppKit.NSUserInterfaceCompressionOptions.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> NsUserInterfaceCompressionOptions {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSUserInterfaceCompressionOptions.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(
        platform: Platform,
        identifier: &str,
    ) -> NsUserInterfaceCompressionOptions {
        let _ = identifier;
        platform.never()
    }

    /// `AppKit.NSUserInterfaceCompressionOptions.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, options: &NsUserInterfaceCompressionOptions) -> bool {
        let _ = options;
        match self.absent {}
    }

    /// `AppKit.NSUserInterfaceCompressionOptions.intersects(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "intersects(_:)"))]
    pub fn intersects(&self, options: &NsUserInterfaceCompressionOptions) -> bool {
        let _ = options;
        match self.absent {}
    }

    /// `AppKit.NSUserInterfaceCompressionOptions.isEmpty`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEmpty"))]
    pub fn is_empty(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSUserInterfaceCompressionOptions.union(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "union(_:)"))]
    pub fn union_(
        &self,
        options: &NsUserInterfaceCompressionOptions,
    ) -> NsUserInterfaceCompressionOptions {
        let _ = options;
        match self.absent {}
    }

    /// `AppKit.NSUserInterfaceCompressionOptions.subtracting(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "subtracting(_:)"))]
    pub fn subtracting(
        &self,
        options: &NsUserInterfaceCompressionOptions,
    ) -> NsUserInterfaceCompressionOptions {
        let _ = options;
        match self.absent {}
    }

    /// `AppKit.NSUserInterfaceCompressionOptions.hideImages`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hideImages"))]
    pub fn hide_images(platform: Platform) -> NsUserInterfaceCompressionOptions {
        platform.never()
    }

    /// `AppKit.NSUserInterfaceCompressionOptions.hideText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hideText"))]
    pub fn hide_text(platform: Platform) -> NsUserInterfaceCompressionOptions {
        platform.never()
    }
}

impl NsUserInterfaceCompressionOptions {
    /// `AppKit.NSUserInterfaceCompressionOptions.reduceMetrics`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "reduceMetrics"))]
    pub fn reduce_metrics(platform: Platform) -> NsUserInterfaceCompressionOptions {
        platform.never()
    }

    /// `AppKit.NSUserInterfaceCompressionOptions.breakEqualWidths`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "breakEqualWidths"))]
    pub fn break_equal_widths(platform: Platform) -> NsUserInterfaceCompressionOptions {
        platform.never()
    }

    /// `AppKit.NSUserInterfaceCompressionOptions.standardOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standardOptions"))]
    pub fn standard_options(platform: Platform) -> NsUserInterfaceCompressionOptions {
        platform.never()
    }
}

/// `AppKit.NSUserInterfaceItemIdentifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSUserInterfaceItemIdentifier")
)]
pub struct NsUserInterfaceItemIdentifier {
    pub(crate) absent: Absent,
}

impl Clone for NsUserInterfaceItemIdentifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsUserInterfaceItemIdentifier {
    /// `AppKit.NSUserInterfaceItemIdentifier.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsUserInterfaceItemIdentifier {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSUserInterfaceItemIdentifier.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsUserInterfaceItemIdentifier {
        let _ = raw_value;
        platform.never()
    }
}
