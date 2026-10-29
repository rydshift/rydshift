// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `SwiftUI.OffsetTransition`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.OffsetTransition"))]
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
    /// `SwiftUI.OffsetTransition.offset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "offset"))]
    pub fn offset(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `SwiftUI.OffsetTransition.offset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "offset", set))]
    pub fn set_offset(&mut self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.OffsetTransition.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, offset: CgSize) -> OffsetTransition {
        let _ = offset;
        platform.never()
    }

    /// `SwiftUI.OffsetTransition.body(content:phase:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "body(content:phase:)", main_actor)
    )]
    pub fn body(
        &self,
        main: MainThread,
        content: &PlaceholderContentView<OffsetTransition>,
        phase: TransitionPhase,
    ) -> SomeView {
        let _ = (content, phase);
        main.never()
    }
}

/// `SwiftUI.OnInsertTableRowModifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.OnInsertTableRowModifier")
)]
pub struct OnInsertTableRowModifier {
    pub(crate) absent: Absent,
}

impl Clone for OnInsertTableRowModifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.OpacityTransition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.OpacityTransition")
)]
pub struct OpacityTransition {
    pub(crate) absent: Absent,
}

impl Clone for OpacityTransition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl OpacityTransition {
    /// `SwiftUI.OpacityTransition.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> OpacityTransition {
        platform.never()
    }

    /// `SwiftUI.OpacityTransition.body(content:phase:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "body(content:phase:)", main_actor)
    )]
    pub fn body(
        &self,
        main: MainThread,
        content: &PlaceholderContentView<OpacityTransition>,
        phase: TransitionPhase,
    ) -> SomeView {
        let _ = (content, phase);
        main.never()
    }

    /// `SwiftUI.OpacityTransition.properties`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "properties", main_actor)
    )]
    pub fn properties(main: MainThread) -> TransitionProperties {
        main.never()
    }
}

/// `SwiftUI.OpenDocumentAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.OpenDocumentAction", available = "macOS 15.0")
)]
pub struct OpenDocumentAction {
    pub(crate) absent: Absent,
}

impl Clone for OpenDocumentAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl OpenDocumentAction {
    /// `SwiftUI.OpenDocumentAction.callAsFunction(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "callAsFunction(at:)",
            throws,
            async,
            main_actor,
            available = "macOS 15.0"
        )
    )]
    pub fn call_as_function(&self, main: MainThread, url: &Url) -> Pending<Result<(), Error>> {
        let _ = url;
        main.never()
    }
}
