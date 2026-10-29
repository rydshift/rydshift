// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.ScrollPhaseChangeContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ScrollPhaseChangeContext")
)]
pub struct ScrollPhaseChangeContext {
    pub(crate) absent: Absent,
}

impl Clone for ScrollPhaseChangeContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ScrollPhaseChangeContext {
    /// `SwiftUI.ScrollPhaseChangeContext.geometry`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "geometry"))]
    pub fn geometry(&self) -> ScrollGeometry {
        match self.absent {}
    }

    /// `SwiftUI.ScrollPhaseChangeContext.velocity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "velocity"))]
    pub fn velocity(&self) -> Option<CgVector> {
        match self.absent {}
    }
}

/// `SwiftUICore.ScrollPosition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.ScrollPosition")
)]
pub struct ScrollPosition {
    pub(crate) absent: Absent,
}

impl Clone for ScrollPosition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ScrollPosition {
    /// `SwiftUICore.ScrollPosition.scrollTo(edge:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollTo(edge:)"))]
    pub fn scroll_to_edge(&mut self, edge: Edge) {
        let _ = edge;
        match self.absent {}
    }

    /// `SwiftUICore.ScrollPosition.scrollTo(point:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollTo(point:)"))]
    pub fn scroll_to_point(&mut self, point: CgPoint) {
        let _ = point;
        match self.absent {}
    }

    /// `SwiftUICore.ScrollPosition.scrollTo(x:y:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollTo(x:y:)"))]
    pub fn scroll_to_x_y(&mut self, x: f64, y: f64) {
        let _ = (x, y);
        match self.absent {}
    }

    /// `SwiftUICore.ScrollPosition.scrollTo(x:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollTo(x:)"))]
    pub fn scroll_to_x(&mut self, x: f64) {
        let _ = x;
        match self.absent {}
    }

    /// `SwiftUICore.ScrollPosition.scrollTo(y:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollTo(y:)"))]
    pub fn scroll_to_y(&mut self, y: f64) {
        let _ = y;
        match self.absent {}
    }

    /// `SwiftUICore.ScrollPosition.isPositionedByUser`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPositionedByUser"))]
    pub fn is_positioned_by_user(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ScrollPosition.isPositionedByUser`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPositionedByUser", set))]
    pub fn set_is_positioned_by_user(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ScrollPosition.edge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "edge"))]
    pub fn edge(&self) -> Option<Edge> {
        match self.absent {}
    }

    /// `SwiftUICore.ScrollPosition.point`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "point"))]
    pub fn point(&self) -> Option<CgPoint> {
        match self.absent {}
    }
}

/// `SwiftUICore.ScrollTarget`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.ScrollTarget"))]
pub struct ScrollTarget {
    pub(crate) absent: Absent,
}

impl Clone for ScrollTarget {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ScrollTarget {
    /// `SwiftUICore.ScrollTarget.rect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rect"))]
    pub fn rect(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ScrollTarget.rect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rect", set))]
    pub fn set_rect(&mut self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ScrollTarget.anchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "anchor"))]
    pub fn anchor(&self) -> Option<UnitPoint> {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ScrollTarget.anchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "anchor", set))]
    pub fn set_anchor(&mut self, value: Option<&UnitPoint>) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ScrollTarget.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.ScrollTargetBehaviorContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ScrollTargetBehaviorContext")
)]
pub struct ScrollTargetBehaviorContext {
    pub(crate) absent: Absent,
}

impl Clone for ScrollTargetBehaviorContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ScrollTargetBehaviorContext {
    /// `SwiftUI.ScrollTargetBehaviorContext.originalTarget`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "originalTarget"))]
    pub fn original_target(&self) -> ScrollTarget {
        match self.absent {}
    }

    /// `SwiftUI.ScrollTargetBehaviorContext.velocity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "velocity"))]
    pub fn velocity(&self) -> CgVector {
        match self.absent {}
    }

    /// `SwiftUI.ScrollTargetBehaviorContext.contentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentSize"))]
    pub fn content_size(&self) -> CgSize {
        match self.absent {}
    }

    /// `SwiftUI.ScrollTargetBehaviorContext.containerSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "containerSize"))]
    pub fn container_size(&self) -> CgSize {
        match self.absent {}
    }

    /// `SwiftUI.ScrollTargetBehaviorContext.axes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "axes"))]
    pub fn axes(&self) -> AxisSet {
        match self.absent {}
    }
}

/// `SwiftUI.ScrollTransitionConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ScrollTransitionConfiguration")
)]
pub struct ScrollTransitionConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for ScrollTransitionConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
