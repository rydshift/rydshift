// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.NavigationSplitViewStyleConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.NavigationSplitViewStyleConfiguration")
)]
pub struct NavigationSplitViewStyleConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for NavigationSplitViewStyleConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.NavigationSplitViewVisibility`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.NavigationSplitViewVisibility")
)]
pub struct NavigationSplitViewVisibility {
    pub(crate) absent: Absent,
}

impl Clone for NavigationSplitViewVisibility {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NavigationSplitViewVisibility {
    /// `SwiftUI.NavigationSplitViewVisibility.detailOnly`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "detailOnly"))]
    pub fn detail_only(platform: Platform) -> NavigationSplitViewVisibility {
        platform.never()
    }

    /// `SwiftUI.NavigationSplitViewVisibility.doubleColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "doubleColumn"))]
    pub fn double_column(platform: Platform) -> NavigationSplitViewVisibility {
        platform.never()
    }

    /// `SwiftUI.NavigationSplitViewVisibility.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> NavigationSplitViewVisibility {
        platform.never()
    }

    /// `SwiftUI.NavigationSplitViewVisibility.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> NavigationSplitViewVisibility {
        platform.never()
    }
}

/// `SwiftUI.NavigationStack`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.NavigationStack"))]
pub struct NavigationStack<Data, Root: View> {
    pub(crate) absent: Absent,
    data: PhantomData<Data>,
    root: PhantomData<Root>,
}

impl<Data, Root: View> Clone for NavigationStack<Data, Root> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.data, self.root);
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.NavigationStack` to `SwiftUI.View`.
impl<Data, Root: View> View for NavigationStack<Data, Root> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.data, self.root);
        main.never::<SomeView>()
    }
}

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

/// `SwiftUI.NewDocumentButton`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.NewDocumentButton")
)]
pub struct NewDocumentButton<Label: View> {
    pub(crate) absent: Absent,
    label: PhantomData<Label>,
}

impl<Label: View> Clone for NewDocumentButton<Label> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.label;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.NewDocumentButton` to `SwiftUI.View`.
impl<Label: View> View for NewDocumentButton<Label> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.label);
        main.never::<SomeView>()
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
