// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl MeshGradient {
    /// `SwiftUICore.MeshGradient.width`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "width"))]
    pub fn width(&self) -> isize {
        match self.absent {}
    }

    /// Sets `SwiftUICore.MeshGradient.width`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "width", set))]
    pub fn set_width(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.MeshGradient.height`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "height"))]
    pub fn height(&self) -> isize {
        match self.absent {}
    }

    /// Sets `SwiftUICore.MeshGradient.height`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "height", set))]
    pub fn set_height(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.MeshGradient.background`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "background"))]
    pub fn background(&self) -> Color {
        match self.absent {}
    }

    /// Sets `SwiftUICore.MeshGradient.background`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "background", set))]
    pub fn set_background(&mut self, value: &Color) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.MeshGradient.smoothsColors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "smoothsColors"))]
    pub fn smooths_colors(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUICore.MeshGradient.smoothsColors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "smoothsColors", set))]
    pub fn set_smooths_colors(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.MeshGradient.colorSpace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorSpace"))]
    pub fn color_space(&self) -> GradientColorSpace {
        match self.absent {}
    }

    /// Sets `SwiftUICore.MeshGradient.colorSpace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorSpace", set))]
    pub fn set_color_space(&mut self, value: &GradientColorSpace) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUICore.MeshGradient.BezierPoint`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.MeshGradient.BezierPoint")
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

/// `SwiftUICore.MoveTransition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.MoveTransition")
)]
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
    /// `SwiftUICore.MoveTransition.edge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "edge"))]
    pub fn edge(&self) -> Edge {
        match self.absent {}
    }

    /// Sets `SwiftUICore.MoveTransition.edge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "edge", set))]
    pub fn set_edge(&mut self, value: Edge) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.MoveTransition.init(edge:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(edge:)"))]
    pub fn with_edge(platform: Platform, edge: Edge) -> MoveTransition {
        let _ = edge;
        platform.never()
    }
}

/// `SwiftUICore.NamedCoordinateSpace`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.NamedCoordinateSpace")
)]
pub struct NamedCoordinateSpace {
    pub(crate) absent: Absent,
}

impl Clone for NamedCoordinateSpace {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUICore.Namespace`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Namespace"))]
pub struct Namespace {
    pub(crate) absent: Absent,
}

impl Clone for Namespace {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Namespace {
    /// `SwiftUICore.Namespace.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Namespace {
        platform.never()
    }

    /// `SwiftUICore.Namespace.wrappedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wrappedValue"))]
    pub fn wrapped_value(&self) -> NamespaceId {
        match self.absent {}
    }
}

/// `SwiftUICore.Namespace.ID`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Namespace.ID"))]
pub struct NamespaceId {
    pub(crate) absent: Absent,
}

impl Clone for NamespaceId {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NamespaceId {
    /// `SwiftUICore.Namespace.ID.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.NavigationBarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.NavigationBarItem",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct NavigationBarItem {
    pub(crate) absent: Absent,
}

impl Clone for NavigationBarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.NavigationControlGroupStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.NavigationControlGroupStyle")
)]
pub struct NavigationControlGroupStyle {
    pub(crate) absent: Absent,
}

impl Clone for NavigationControlGroupStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
