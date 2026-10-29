// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.NewDocumentAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.NewDocumentAction", available = "macOS 15.0")
)]
pub struct NewDocumentAction {
    pub(crate) absent: Absent,
}

impl Clone for NewDocumentAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.NSHostingSceneBridgingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.NSHostingSceneBridgingOptions",
        available = "macOS 15.0"
    )
)]
pub struct NsHostingSceneBridgingOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsHostingSceneBridgingOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsHostingSceneBridgingOptions {
    /// `SwiftUI.NSHostingSceneBridgingOptions.rawValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "rawValue", available = "macOS 15.0")
    )]
    pub fn raw_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.NSHostingSceneBridgingOptions.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", available = "macOS 15.0")
    )]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> NsHostingSceneBridgingOptions {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.NSHostingSceneBridgingOptions.title`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "title", available = "macOS 15.0")
    )]
    pub fn title(platform: Platform) -> NsHostingSceneBridgingOptions {
        platform.never()
    }

    /// `SwiftUI.NSHostingSceneBridgingOptions.toolbars`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "toolbars", available = "macOS 15.0")
    )]
    pub fn toolbars(platform: Platform) -> NsHostingSceneBridgingOptions {
        platform.never()
    }

    /// `SwiftUI.NSHostingSceneBridgingOptions.all`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "all", available = "macOS 15.0")
    )]
    pub fn all(platform: Platform) -> NsHostingSceneBridgingOptions {
        platform.never()
    }
}

/// `SwiftUI.NSHostingSizingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.NSHostingSizingOptions", available = "macOS 15.0")
)]
pub struct NsHostingSizingOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsHostingSizingOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsHostingSizingOptions {
    /// `SwiftUI.NSHostingSizingOptions.rawValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "rawValue", available = "macOS 15.0")
    )]
    pub fn raw_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.NSHostingSizingOptions.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", available = "macOS 15.0")
    )]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> NsHostingSizingOptions {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.NSHostingSizingOptions.minSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "minSize", available = "macOS 15.0")
    )]
    pub fn min_size(platform: Platform) -> NsHostingSizingOptions {
        platform.never()
    }

    /// `SwiftUI.NSHostingSizingOptions.intrinsicContentSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "intrinsicContentSize", available = "macOS 15.0")
    )]
    pub fn intrinsic_content_size(platform: Platform) -> NsHostingSizingOptions {
        platform.never()
    }

    /// `SwiftUI.NSHostingSizingOptions.maxSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "maxSize", available = "macOS 15.0")
    )]
    pub fn max_size(platform: Platform) -> NsHostingSizingOptions {
        platform.never()
    }

    /// `SwiftUI.NSHostingSizingOptions.preferredContentSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "preferredContentSize", available = "macOS 15.0")
    )]
    pub fn preferred_content_size(platform: Platform) -> NsHostingSizingOptions {
        platform.never()
    }

    /// `SwiftUI.NSHostingSizingOptions.standardBounds`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "standardBounds", available = "macOS 15.0")
    )]
    pub fn standard_bounds(platform: Platform) -> NsHostingSizingOptions {
        platform.never()
    }
}

/// `Foundation.NSUserActivity.TypedPayloadError`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.NSUserActivity.TypedPayloadError")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsUserActivityTypedPayloadError {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "invalidContent"))]
    InvalidContent,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "encodingError"))]
    EncodingError,
}

/// `SwiftUICore.OffsetTransition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.OffsetTransition")
)]
pub struct OffsetTransition {
    pub(crate) absent: Absent,
}

impl Clone for OffsetTransition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl OffsetTransition {
    /// `SwiftUICore.OffsetTransition.offset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "offset"))]
    pub fn offset(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `SwiftUICore.OffsetTransition.offset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "offset", set))]
    pub fn set_offset(&mut self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.OffsetTransition.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, offset: CgSize) -> OffsetTransition {
        let _ = offset;
        platform.never()
    }
}
