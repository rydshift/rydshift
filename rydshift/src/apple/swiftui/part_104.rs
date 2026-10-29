// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl ScrollGeometry {
    /// `SwiftUI.ScrollGeometry.init(contentOffset:contentSize:contentInsets:containerSize:)`.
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

    /// `SwiftUI.ScrollGeometry.debugDescription`.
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

/// `SwiftUI.ScrollPhase`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.ScrollPhase"))]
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

/// `SwiftUI.ScrollPosition`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ScrollPosition"))]
pub struct ScrollPosition {
    pub(crate) absent: Absent,
}

impl Clone for ScrollPosition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
