// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUICore.ScrollGeometry`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.ScrollGeometry")
)]
pub struct ScrollGeometry {
    pub(crate) absent: Absent,
}

impl Clone for ScrollGeometry {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ScrollGeometry {
    /// `SwiftUICore.ScrollGeometry.contentOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentOffset"))]
    pub fn content_offset(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ScrollGeometry.contentOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentOffset", set))]
    pub fn set_content_offset(&mut self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ScrollGeometry.contentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentSize"))]
    pub fn content_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ScrollGeometry.contentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentSize", set))]
    pub fn set_content_size(&mut self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ScrollGeometry.contentInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentInsets"))]
    pub fn content_insets(&self) -> EdgeInsets {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ScrollGeometry.contentInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentInsets", set))]
    pub fn set_content_insets(&mut self, value: &EdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ScrollGeometry.containerSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "containerSize"))]
    pub fn container_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ScrollGeometry.containerSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "containerSize", set))]
    pub fn set_container_size(&mut self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ScrollGeometry.visibleRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visibleRect"))]
    pub fn visible_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `SwiftUICore.ScrollGeometry.bounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounds"))]
    pub fn bounds(&self) -> CgRect {
        match self.absent {}
    }
}

impl ScrollGeometry {
    /// `SwiftUICore.ScrollGeometry.init(contentOffset:contentSize:contentInsets:containerSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(contentOffset:contentSize:contentInsets:containerSize:)"
        )
    )]
    pub fn with_content_offset_content_size_content_insets_container_size(
        platform: Platform,
        content_offset: CgPoint,
        content_size: CgSize,
        content_insets: &EdgeInsets,
        container_size: CgSize,
    ) -> ScrollGeometry {
        let _ = (content_offset, content_size, content_insets, container_size);
        platform.never()
    }

    /// `SwiftUICore.ScrollGeometry.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `SwiftUI.ScrollIndicatorVisibility`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ScrollIndicatorVisibility")
)]
pub struct ScrollIndicatorVisibility {
    pub(crate) absent: Absent,
}

impl Clone for ScrollIndicatorVisibility {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ScrollIndicatorVisibility {
    /// `SwiftUI.ScrollIndicatorVisibility.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> ScrollIndicatorVisibility {
        platform.never()
    }

    /// `SwiftUI.ScrollIndicatorVisibility.visible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "visible"))]
    pub fn visible(platform: Platform) -> ScrollIndicatorVisibility {
        platform.never()
    }

    /// `SwiftUI.ScrollIndicatorVisibility.hidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hidden"))]
    pub fn hidden(platform: Platform) -> ScrollIndicatorVisibility {
        platform.never()
    }

    /// `SwiftUI.ScrollIndicatorVisibility.never`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "never"))]
    pub fn never_(platform: Platform) -> ScrollIndicatorVisibility {
        platform.never()
    }
}

/// `SwiftUI.ScrollInputBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ScrollInputBehavior")
)]
pub struct ScrollInputBehavior {
    pub(crate) absent: Absent,
}

impl Clone for ScrollInputBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ScrollInputBehavior {
    /// `SwiftUI.ScrollInputBehavior.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> ScrollInputBehavior {
        platform.never()
    }

    /// `SwiftUI.ScrollInputBehavior.enabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "enabled"))]
    pub fn enabled(platform: Platform) -> ScrollInputBehavior {
        platform.never()
    }

    /// `SwiftUI.ScrollInputBehavior.disabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "disabled"))]
    pub fn disabled(platform: Platform) -> ScrollInputBehavior {
        platform.never()
    }
}

/// `SwiftUI.ScrollInputKind`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ScrollInputKind"))]
pub struct ScrollInputKind {
    pub(crate) absent: Absent,
}

impl Clone for ScrollInputKind {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUICore.ScrollPhase`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUICore.ScrollPhase"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ScrollPhase {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "idle"))]
    Idle,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tracking"))]
    Tracking,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "interacting"))]
    Interacting,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "decelerating"))]
    Decelerating,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "animating"))]
    Animating,
}
