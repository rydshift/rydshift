// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.GroupedFormStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.GroupedFormStyle"))]
pub struct GroupedFormStyle {
    pub(crate) absent: Absent,
}

impl Clone for GroupedFormStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GroupedFormStyle {
    /// `SwiftUI.GroupedFormStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> GroupedFormStyle {
        platform.never()
    }

    /// `SwiftUI.GroupedFormStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(&self, main: MainThread, configuration: &FormStyleConfiguration) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.GroupedListStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.GroupedListStyle",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct GroupedListStyle {
    pub(crate) absent: Absent,
}

impl Clone for GroupedListStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GroupedListStyle {
    /// `SwiftUI.GroupedListStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> GroupedListStyle {
        platform.never()
    }
}

/// `SwiftUI.GroupedTabViewStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GroupedTabViewStyle", available = "macOS 15.0")
)]
pub struct GroupedTabViewStyle {
    pub(crate) absent: Absent,
}

impl Clone for GroupedTabViewStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GroupedTabViewStyle {
    /// `SwiftUI.GroupedTabViewStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> GroupedTabViewStyle {
        platform.never()
    }
}

/// `SwiftUI.HSplitView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.HSplitView", available = "macOS 15.0")
)]
pub struct HSplitView<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for HSplitView<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.HSplitView` to `SwiftUI.View`.
impl<Content: View> View for HSplitView<Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.content);
        main.never::<SomeView>()
    }
}

impl<Content: View> HSplitView<Content> {
    /// `SwiftUI.HSplitView.init(content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(content:)",
            available = "macOS 15.0",
            builder = "content"
        )
    )]
    pub fn with_content(platform: Platform, content: Content) -> HSplitView<Content> {
        let _ = content;
        platform.never()
    }
}

/// `SwiftUI.HStack`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.HStack"))]
pub struct HStack<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for HStack<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.HStack` to `SwiftUI.View`.
impl<Content: View> View for HStack<Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.content);
        main.never::<SomeView>()
    }
}

impl<Content: View> HStack<Content> {
    /// `SwiftUI.HStack.init(alignment:spacing:content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(alignment:spacing:content:)",
            builder = "content",
            measured = "spacing"
        )
    )]
    pub fn with_alignment_spacing_content(
        platform: Platform,
        alignment: &VerticalAlignment,
        spacing: Option<f64>,
        content: Content,
    ) -> HStack<Content> {
        let _ = (alignment, spacing, content);
        platform.never()
    }
}

/// `SwiftUI.HStackLayout`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.HStackLayout"))]
pub struct HStackLayout {
    pub(crate) absent: Absent,
}

impl Clone for HStackLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl HStackLayout {
    /// `SwiftUI.HStackLayout.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> VerticalAlignment {
        match self.absent {}
    }

    /// Sets `SwiftUI.HStackLayout.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment", set))]
    pub fn set_alignment(&mut self, value: &VerticalAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.HStackLayout.init(alignment:spacing:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(alignment:spacing:)", measured = "spacing")
    )]
    pub fn with_alignment_spacing(
        platform: Platform,
        alignment: &VerticalAlignment,
        spacing: Option<f64>,
    ) -> HStackLayout {
        let _ = (alignment, spacing);
        platform.never()
    }
}
