// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.VSplitView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.VSplitView", available = "macOS 15.0")
)]
pub struct VSplitView<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for VSplitView<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.VSplitView` to `SwiftUI.View`.
impl<Content: View> View for VSplitView<Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.content);
        main.never::<SomeView>()
    }
}

impl<Content: View> VSplitView<Content> {
    /// `SwiftUI.VSplitView.init(content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(content:)",
            available = "macOS 15.0",
            builder = "content"
        )
    )]
    pub fn with_content(platform: Platform, content: Content) -> VSplitView<Content> {
        let _ = content;
        platform.never()
    }
}

/// `SwiftUI.VStack`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.VStack"))]
pub struct VStack<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for VStack<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.VStack` to `SwiftUI.View`.
impl<Content: View> View for VStack<Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.content);
        main.never::<SomeView>()
    }
}

impl<Content: View> VStack<Content> {
    /// `SwiftUI.VStack.init(alignment:spacing:content:)`.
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
        alignment: &HorizontalAlignment,
        spacing: Option<f64>,
        content: Content,
    ) -> VStack<Content> {
        let _ = (alignment, spacing, content);
        platform.never()
    }
}

/// `SwiftUI.VStackLayout`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.VStackLayout"))]
pub struct VStackLayout {
    pub(crate) absent: Absent,
}

impl Clone for VStackLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl VStackLayout {
    /// `SwiftUI.VStackLayout.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> HorizontalAlignment {
        match self.absent {}
    }

    /// Sets `SwiftUI.VStackLayout.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment", set))]
    pub fn set_alignment(&mut self, value: &HorizontalAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.VStackLayout.init(alignment:spacing:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(alignment:spacing:)", measured = "spacing")
    )]
    pub fn with_alignment_spacing(
        platform: Platform,
        alignment: &HorizontalAlignment,
        spacing: Option<f64>,
    ) -> VStackLayout {
        let _ = (alignment, spacing);
        platform.never()
    }
}

/// `SwiftUI.VerticalAlignment`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.VerticalAlignment")
)]
pub struct VerticalAlignment {
    pub(crate) absent: Absent,
}

impl Clone for VerticalAlignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl VerticalAlignment {
    /// `SwiftUI.VerticalAlignment.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "top"))]
    pub fn top(platform: Platform) -> VerticalAlignment {
        platform.never()
    }

    /// `SwiftUI.VerticalAlignment.center`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "center"))]
    pub fn center(platform: Platform) -> VerticalAlignment {
        platform.never()
    }

    /// `SwiftUI.VerticalAlignment.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottom"))]
    pub fn bottom(platform: Platform) -> VerticalAlignment {
        platform.never()
    }

    /// `SwiftUI.VerticalAlignment.firstTextBaseline`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "firstTextBaseline"))]
    pub fn first_text_baseline(platform: Platform) -> VerticalAlignment {
        platform.never()
    }

    /// `SwiftUI.VerticalAlignment.lastTextBaseline`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lastTextBaseline"))]
    pub fn last_text_baseline(platform: Platform) -> VerticalAlignment {
        platform.never()
    }
}

/// `SwiftUI.VerticalDirection`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.VerticalDirection"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum VerticalDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "up"))]
    Up,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "down"))]
    Down,
}

/// `SwiftUI.VerticalDirection.Set`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.VerticalDirection.Set")
)]
pub struct VerticalDirectionSet {
    pub(crate) absent: Absent,
}

impl Clone for VerticalDirectionSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
