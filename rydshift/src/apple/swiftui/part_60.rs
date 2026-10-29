// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl LabeledContentStyleConfiguration {
    /// `SwiftUI.LabeledContentStyleConfiguration.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label"))]
    pub fn label(&self) -> LabeledContentStyleConfigurationLabel {
        match self.absent {}
    }

    /// `SwiftUI.LabeledContentStyleConfiguration.content`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "content"))]
    pub fn content(&self) -> LabeledContentStyleConfigurationContent {
        match self.absent {}
    }
}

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

/// `SwiftUICore.LayoutDirection`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUICore.LayoutDirection"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LayoutDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leftToRight"))]
    LeftToRight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rightToLeft"))]
    RightToLeft,
}

/// `SwiftUICore.LayoutProperties`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.LayoutProperties")
)]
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
    /// `SwiftUICore.LayoutProperties.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> LayoutProperties {
        platform.never()
    }

    /// `SwiftUICore.LayoutProperties.stackOrientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stackOrientation"))]
    pub fn stack_orientation(&self) -> Option<Axis> {
        match self.absent {}
    }

    /// Sets `SwiftUICore.LayoutProperties.stackOrientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stackOrientation", set))]
    pub fn set_stack_orientation(&mut self, value: Option<Axis>) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUICore.LayoutSubview`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.LayoutSubview")
)]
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
    /// `SwiftUICore.LayoutSubview.containerValues`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "containerValues", module = "SwiftUI")
    )]
    pub fn container_values(&self) -> ContainerValues {
        match self.absent {}
    }

    /// `SwiftUICore.LayoutSubview.priority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "priority"))]
    pub fn priority(&self) -> f64 {
        match self.absent {}
    }

    /// `SwiftUICore.LayoutSubview.sizeThatFits(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sizeThatFits(_:)"))]
    pub fn size_that_fits(&self, proposal: &ProposedViewSize) -> CgSize {
        let _ = proposal;
        match self.absent {}
    }

    /// `SwiftUICore.LayoutSubview.dimensions(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dimensions(in:)"))]
    pub fn dimensions(&self, proposal: &ProposedViewSize) -> ViewDimensions {
        let _ = proposal;
        match self.absent {}
    }

    /// `SwiftUICore.LayoutSubview.spacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "spacing"))]
    pub fn spacing(&self) -> ViewSpacing {
        match self.absent {}
    }

    /// `SwiftUICore.LayoutSubview.place(at:anchor:proposal:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "place(at:anchor:proposal:)"))]
    pub fn place(&self, position: CgPoint, anchor: &UnitPoint, proposal: &ProposedViewSize) {
        let _ = (position, anchor, proposal);
        match self.absent {}
    }
}

/// `SwiftUICore.LayoutSubviews`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.LayoutSubviews")
)]
pub struct LayoutSubviews {
    pub(crate) absent: Absent,
}

impl Clone for LayoutSubviews {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LayoutSubviews {
    /// `SwiftUICore.LayoutSubviews.layoutDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutDirection"))]
    pub fn layout_direction(&self) -> LayoutDirection {
        match self.absent {}
    }

    /// Sets `SwiftUICore.LayoutSubviews.layoutDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutDirection", set))]
    pub fn set_layout_direction(&mut self, value: LayoutDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.LayoutSubviews.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUICore.LayoutSubviews.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUICore.LayoutSubviews.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get(&self, index: isize) -> LayoutSubview {
        let _ = index;
        match self.absent {}
    }
}

/// `SwiftUICore.LegibilityWeight`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUICore.LegibilityWeight"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LegibilityWeight {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "regular"))]
    Regular,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bold"))]
    Bold,
}
