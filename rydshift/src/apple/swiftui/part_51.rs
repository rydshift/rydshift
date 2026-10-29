// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl ForegroundStyle {
    /// `SwiftUI.ForegroundStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> ForegroundStyle {
        platform.never()
    }
}

/// `SwiftUI.Form`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Form"))]
pub struct Form<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for Form<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Form` to `SwiftUI.View`.
impl<Content: View> View for Form<Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.content);
        main.never::<SomeView>()
    }
}

impl<Content: View> Form<Content> {
    /// `SwiftUI.Form.init(content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(content:)", builder = "content")
    )]
    pub fn with_content(platform: Platform, content: Content) -> Form<Content> {
        let _ = content;
        platform.never()
    }
}

/// `SwiftUI.FormPresentationSizing`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.FormPresentationSizing")
)]
pub struct FormPresentationSizing {
    pub(crate) absent: Absent,
}

impl Clone for FormPresentationSizing {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl FormPresentationSizing {
    /// `SwiftUI.FormPresentationSizing.proposedSize(for:context:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "proposedSize(for:context:)"))]
    pub fn proposed_size(
        &self,
        root: &PresentationSizingRoot,
        context: &PresentationSizingContext,
    ) -> ProposedViewSize {
        let _ = (root, context);
        match self.absent {}
    }
}

/// `SwiftUI.FormStyleConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.FormStyleConfiguration")
)]
pub struct FormStyleConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for FormStyleConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl FormStyleConfiguration {
    /// `SwiftUI.FormStyleConfiguration.content`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "content"))]
    pub fn content(&self) -> FormStyleConfigurationContent {
        match self.absent {}
    }
}

/// `SwiftUI.FormStyleConfiguration.Content`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.FormStyleConfiguration.Content")
)]
pub struct FormStyleConfigurationContent {
    pub(crate) absent: Absent,
}

impl Clone for FormStyleConfigurationContent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.FormStyleConfiguration.Content` to `SwiftUI.View`.
impl View for FormStyleConfigurationContent {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.FrameResizeDirection.Set`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.FrameResizeDirection.Set",
        available = "macOS 15.0"
    )
)]
pub struct FrameResizeDirectionSet {
    pub(crate) absent: Absent,
}

impl Clone for FrameResizeDirectionSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl FrameResizeDirectionSet {
    /// `SwiftUI.FrameResizeDirection.Set.rawValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "rawValue", available = "macOS 15.0")
    )]
    pub fn raw_value(&self) -> i8 {
        match self.absent {}
    }

    /// `SwiftUI.FrameResizeDirection.Set.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", available = "macOS 15.0")
    )]
    pub fn with_raw_value(platform: Platform, raw_value: i8) -> FrameResizeDirectionSet {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.FrameResizeDirection.Set.inward`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "inward", available = "macOS 15.0")
    )]
    pub fn inward(platform: Platform) -> FrameResizeDirectionSet {
        platform.never()
    }

    /// `SwiftUI.FrameResizeDirection.Set.outward`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "outward", available = "macOS 15.0")
    )]
    pub fn outward(platform: Platform) -> FrameResizeDirectionSet {
        platform.never()
    }

    /// `SwiftUI.FrameResizeDirection.Set.all`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "all", available = "macOS 15.0")
    )]
    pub fn all(platform: Platform) -> FrameResizeDirectionSet {
        platform.never()
    }
}
