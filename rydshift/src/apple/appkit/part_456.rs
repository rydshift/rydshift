// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `AppKit.NSUserInterfaceCompressionOptions.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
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

/// `AppKit.NSUserInterfaceLayoutDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSUserInterfaceLayoutDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsUserInterfaceLayoutDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leftToRight"))]
    LeftToRight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rightToLeft"))]
    RightToLeft,
}

/// `AppKit.NSUserInterfaceLayoutOrientation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSUserInterfaceLayoutOrientation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsUserInterfaceLayoutOrientation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "horizontal"))]
    Horizontal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "vertical"))]
    Vertical,
}

/// `AppKit.NSVerticalDirection`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSVerticalDirection"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsVerticalDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "up"))]
    Up,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "down"))]
    Down,
}

/// `AppKit.NSVerticalDirection.Set`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSVerticalDirection.Set")
)]
pub struct NsVerticalDirectionSet {
    pub(crate) absent: Absent,
}

impl Clone for NsVerticalDirectionSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
