// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.LabeledContentStyleConfiguration.Content`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.LabeledContentStyleConfiguration.Content")
)]
pub struct LabeledContentStyleConfigurationContent {
    pub(crate) absent: Absent,
}

impl Clone for LabeledContentStyleConfigurationContent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.LabeledContentStyleConfiguration.Content` to `SwiftUI.View`.
impl View for LabeledContentStyleConfigurationContent {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.LabeledContentStyleConfiguration.Label`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.LabeledContentStyleConfiguration.Label")
)]
pub struct LabeledContentStyleConfigurationLabel {
    pub(crate) absent: Absent,
}

impl Clone for LabeledContentStyleConfigurationLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.LabeledContentStyleConfiguration.Label` to `SwiftUI.View`.
impl View for LabeledContentStyleConfigurationLabel {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.LabeledControlGroupContent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.LabeledControlGroupContent")
)]
pub struct LabeledControlGroupContent<Content: View, Label: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
    label: PhantomData<Label>,
}

impl<Content: View, Label: View> Clone for LabeledControlGroupContent<Content, Label> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.content, self.label);
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.LabeledControlGroupContent` to `SwiftUI.View`.
impl<Content: View, Label: View> View for LabeledControlGroupContent<Content, Label> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.content, self.label);
        main.never::<SomeView>()
    }
}

/// `SwiftUI.LabeledToolbarItemGroupContent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.LabeledToolbarItemGroupContent")
)]
pub struct LabeledToolbarItemGroupContent<Content: View, Label: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
    label: PhantomData<Label>,
}

impl<Content: View, Label: View> Clone for LabeledToolbarItemGroupContent<Content, Label> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.content, self.label);
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.LabeledToolbarItemGroupContent` to `SwiftUI.View`.
impl<Content: View, Label: View> View for LabeledToolbarItemGroupContent<Content, Label> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.content, self.label);
        main.never::<SomeView>()
    }
}

/// `SwiftUI.LayoutDirection`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.LayoutDirection"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LayoutDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leftToRight"))]
    LeftToRight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rightToLeft"))]
    RightToLeft,
}

/// `SwiftUI.LayoutProperties`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.LayoutProperties"))]
pub struct LayoutProperties {
    pub(crate) absent: Absent,
}

impl Clone for LayoutProperties {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LayoutProperties {
    /// `SwiftUI.LayoutProperties.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> LayoutProperties {
        platform.never()
    }

    /// `SwiftUI.LayoutProperties.stackOrientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stackOrientation"))]
    pub fn stack_orientation(&self) -> Option<Axis> {
        match self.absent {}
    }

    /// Sets `SwiftUI.LayoutProperties.stackOrientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stackOrientation", set))]
    pub fn set_stack_orientation(&mut self, value: Option<Axis>) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUI.LayoutSubview`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.LayoutSubview"))]
pub struct LayoutSubview {
    pub(crate) absent: Absent,
}

impl Clone for LayoutSubview {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LayoutSubview {
    /// `SwiftUI.LayoutSubview.containerValues`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "containerValues"))]
    pub fn container_values(&self) -> ContainerValues {
        match self.absent {}
    }

    /// `SwiftUI.LayoutSubview.priority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "priority"))]
    pub fn priority(&self) -> f64 {
        match self.absent {}
    }

    /// `SwiftUI.LayoutSubview.sizeThatFits(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sizeThatFits(_:)"))]
    pub fn size_that_fits(&self, proposal: &ProposedViewSize) -> CgSize {
        let _ = proposal;
        match self.absent {}
    }

    /// `SwiftUI.LayoutSubview.dimensions(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dimensions(in:)"))]
    pub fn dimensions(&self, proposal: &ProposedViewSize) -> ViewDimensions {
        let _ = proposal;
        match self.absent {}
    }

    /// `SwiftUI.LayoutSubview.spacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "spacing"))]
    pub fn spacing(&self) -> ViewSpacing {
        match self.absent {}
    }

    /// `SwiftUI.LayoutSubview.place(at:anchor:proposal:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "place(at:anchor:proposal:)"))]
    pub fn place(&self, position: CgPoint, anchor: &UnitPoint, proposal: &ProposedViewSize) {
        let _ = (position, anchor, proposal);
        match self.absent {}
    }
}

/// `SwiftUI.LayoutSubviews`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.LayoutSubviews"))]
pub struct LayoutSubviews {
    pub(crate) absent: Absent,
}

impl Clone for LayoutSubviews {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
