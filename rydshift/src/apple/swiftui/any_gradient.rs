// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUICore.AnyGradient`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.AnyGradient"))]
pub struct AnyGradient {
    pub(crate) absent: Absent,
}

impl Clone for AnyGradient {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyGradient {
    /// `SwiftUICore.AnyGradient.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, gradient: &Gradient) -> AnyGradient {
        let _ = gradient;
        platform.never()
    }

    /// `SwiftUICore.AnyGradient.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUICore.AnyGradient.colorSpace(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "colorSpace(_:)"))]
    pub fn color_space(&self, space: &GradientColorSpace) -> AnyGradient {
        let _ = space;
        match self.absent {}
    }
}

/// `SwiftUICore.AnyLayout`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.AnyLayout"))]
pub struct AnyLayout {
    pub(crate) absent: Absent,
}

impl Clone for AnyLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyLayout {
    /// `SwiftUICore.AnyLayout.makeCache(subviews:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeCache(subviews:)"))]
    pub fn make_cache(&self, subviews: &LayoutSubviews) -> AnyLayoutCache {
        let _ = subviews;
        match self.absent {}
    }
}

/// `SwiftUICore.AnyLayout.Cache`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.AnyLayout.Cache")
)]
pub struct AnyLayoutCache {
    pub(crate) absent: Absent,
}

impl Clone for AnyLayoutCache {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.AnyScrollTargetBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AnyScrollTargetBehavior")
)]
pub struct AnyScrollTargetBehavior {
    pub(crate) absent: Absent,
}

impl Clone for AnyScrollTargetBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUICore.AnyShape`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.AnyShape"))]
pub struct AnyShape {
    pub(crate) absent: Absent,
}

impl Clone for AnyShape {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyShape {
    /// `SwiftUICore.AnyShape.path(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "path(in:)"))]
    pub fn path(&self, rect: CgRect) -> Path {
        let _ = rect;
        match self.absent {}
    }

    /// `SwiftUICore.AnyShape.sizeThatFits(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sizeThatFits(_:)"))]
    pub fn size_that_fits(&self, proposal: &ProposedViewSize) -> CgSize {
        let _ = proposal;
        match self.absent {}
    }
}

/// `SwiftUICore.AnyShapeStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.AnyShapeStyle")
)]
pub struct AnyShapeStyle {
    pub(crate) absent: Absent,
}

impl Clone for AnyShapeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUICore.AnyTransition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.AnyTransition")
)]
pub struct AnyTransition {
    pub(crate) absent: Absent,
}

impl Clone for AnyTransition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
