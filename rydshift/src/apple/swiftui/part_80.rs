// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl MeshGradient {
    /// `SwiftUI.MeshGradient.width`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "width"))]
    pub fn width(&self) -> isize {
        match self.absent {}
    }

    /// Sets `SwiftUI.MeshGradient.width`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "width", set))]
    pub fn set_width(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.MeshGradient.height`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "height"))]
    pub fn height(&self) -> isize {
        match self.absent {}
    }

    /// Sets `SwiftUI.MeshGradient.height`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "height", set))]
    pub fn set_height(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.MeshGradient.background`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "background"))]
    pub fn background(&self) -> Color {
        match self.absent {}
    }

    /// Sets `SwiftUI.MeshGradient.background`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "background", set))]
    pub fn set_background(&mut self, value: &Color) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.MeshGradient.smoothsColors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "smoothsColors"))]
    pub fn smooths_colors(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUI.MeshGradient.smoothsColors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "smoothsColors", set))]
    pub fn set_smooths_colors(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.MeshGradient.colorSpace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorSpace"))]
    pub fn color_space(&self) -> GradientColorSpace {
        match self.absent {}
    }

    /// Sets `SwiftUI.MeshGradient.colorSpace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorSpace", set))]
    pub fn set_color_space(&mut self, value: &GradientColorSpace) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUI.MeshGradient.BezierPoint`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.MeshGradient.BezierPoint")
)]
pub struct MeshGradientBezierPoint {
    pub(crate) absent: Absent,
}

impl Clone for MeshGradientBezierPoint {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.ModifiedContent`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ModifiedContent"))]
pub struct ModifiedContent<Content, Modifier> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
    modifier: PhantomData<Modifier>,
}

impl<Content, Modifier> Clone for ModifiedContent<Content, Modifier> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.content, self.modifier);
        match self.absent {}
    }
}

impl<Content, Modifier> ModifiedContent<Content, Modifier> {
    /// `SwiftUI.ModifiedContent.content`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "content"))]
    pub fn content(&self) -> Content
    where
        Content: Copy,
    {
        match self.absent {}
    }

    /// Sets `SwiftUI.ModifiedContent.content`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "content", set))]
    pub fn set_content(&mut self, value: Content)
    where
        Content: Copy,
    {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ModifiedContent.modifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "modifier"))]
    pub fn modifier(&self) -> Modifier
    where
        Modifier: Copy,
    {
        match self.absent {}
    }

    /// Sets `SwiftUI.ModifiedContent.modifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "modifier", set))]
    pub fn set_modifier(&mut self, value: Modifier)
    where
        Modifier: Copy,
    {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ModifiedContent.init(content:modifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(content:modifier:)"))]
    pub fn with_content_modifier(
        platform: Platform,
        content: Content,
        modifier: Modifier,
    ) -> ModifiedContent<Content, Modifier>
    where
        Content: Copy,
        Modifier: Copy,
    {
        let _ = (content, modifier);
        platform.never()
    }
}

/// `SwiftUI.MoveTransition`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.MoveTransition"))]
pub struct MoveTransition {
    pub(crate) absent: Absent,
}

impl Clone for MoveTransition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl MoveTransition {
    /// `SwiftUI.MoveTransition.edge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "edge"))]
    pub fn edge(&self) -> Edge {
        match self.absent {}
    }

    /// Sets `SwiftUI.MoveTransition.edge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "edge", set))]
    pub fn set_edge(&mut self, value: Edge) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.MoveTransition.init(edge:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(edge:)"))]
    pub fn with_edge(platform: Platform, edge: Edge) -> MoveTransition {
        let _ = edge;
        platform.never()
    }

    /// `SwiftUI.MoveTransition.body(content:phase:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "body(content:phase:)", main_actor)
    )]
    pub fn body(
        &self,
        main: MainThread,
        content: &PlaceholderContentView<MoveTransition>,
        phase: TransitionPhase,
    ) -> SomeView {
        let _ = (content, phase);
        main.never()
    }
}

/// `SwiftUI.MultiDatePicker`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.MultiDatePicker",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct MultiDatePicker<Label: View> {
    pub(crate) absent: Absent,
    label: PhantomData<Label>,
}

impl<Label: View> Clone for MultiDatePicker<Label> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.label;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.MultiDatePicker` to `SwiftUI.View`.
impl<Label: View> View for MultiDatePicker<Label> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.label);
        main.never::<SomeView>()
    }
}
