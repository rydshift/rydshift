// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.ScrollBounceBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ScrollBounceBehavior")
)]
pub struct ScrollBounceBehavior {
    pub(crate) absent: Absent,
}

impl Clone for ScrollBounceBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ScrollBounceBehavior {
    /// `SwiftUI.ScrollBounceBehavior.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> ScrollBounceBehavior {
        platform.never()
    }

    /// `SwiftUI.ScrollBounceBehavior.always`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "always"))]
    pub fn always(platform: Platform) -> ScrollBounceBehavior {
        platform.never()
    }

    /// `SwiftUI.ScrollBounceBehavior.basedOnSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "basedOnSize"))]
    pub fn based_on_size(platform: Platform) -> ScrollBounceBehavior {
        platform.never()
    }
}

/// `SwiftUI.ScrollContentOffsetAdjustmentBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ScrollContentOffsetAdjustmentBehavior")
)]
pub struct ScrollContentOffsetAdjustmentBehavior {
    pub(crate) absent: Absent,
}

impl Clone for ScrollContentOffsetAdjustmentBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ScrollContentOffsetAdjustmentBehavior {
    /// `SwiftUI.ScrollContentOffsetAdjustmentBehavior.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> ScrollContentOffsetAdjustmentBehavior {
        platform.never()
    }

    /// `SwiftUI.ScrollContentOffsetAdjustmentBehavior.disabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "disabled"))]
    pub fn disabled(platform: Platform) -> ScrollContentOffsetAdjustmentBehavior {
        platform.never()
    }
}

/// `SwiftUI.ScrollDismissesKeyboardMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ScrollDismissesKeyboardMode")
)]
pub struct ScrollDismissesKeyboardMode {
    pub(crate) absent: Absent,
}

impl Clone for ScrollDismissesKeyboardMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ScrollDismissesKeyboardMode {
    /// `SwiftUI.ScrollDismissesKeyboardMode.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> ScrollDismissesKeyboardMode {
        platform.never()
    }

    /// `SwiftUI.ScrollDismissesKeyboardMode.immediately`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "immediately"))]
    pub fn immediately(platform: Platform) -> ScrollDismissesKeyboardMode {
        platform.never()
    }

    /// `SwiftUI.ScrollDismissesKeyboardMode.interactively`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "interactively"))]
    pub fn interactively(platform: Platform) -> ScrollDismissesKeyboardMode {
        platform.never()
    }

    /// `SwiftUI.ScrollDismissesKeyboardMode.never`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "never"))]
    pub fn never_(platform: Platform) -> ScrollDismissesKeyboardMode {
        platform.never()
    }

    /// `SwiftUI.ScrollDismissesKeyboardMode.hashValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "hashValue",
            available = "macOS 15.2, iOS 18.2, macCatalyst 18.2"
        )
    )]
    pub fn hash_value(&self, since: SinceMacos15_2Ios18_2Catalyst18_2) -> isize {
        let _ = since;
        match self.absent {}
    }
}

/// `SwiftUI.ScrollGeometry`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ScrollGeometry"))]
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
    /// `SwiftUI.ScrollGeometry.contentOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentOffset"))]
    pub fn content_offset(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `SwiftUI.ScrollGeometry.contentOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentOffset", set))]
    pub fn set_content_offset(&mut self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ScrollGeometry.contentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentSize"))]
    pub fn content_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `SwiftUI.ScrollGeometry.contentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentSize", set))]
    pub fn set_content_size(&mut self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ScrollGeometry.contentInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentInsets"))]
    pub fn content_insets(&self) -> EdgeInsets {
        match self.absent {}
    }

    /// Sets `SwiftUI.ScrollGeometry.contentInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentInsets", set))]
    pub fn set_content_insets(&mut self, value: &EdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ScrollGeometry.containerSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "containerSize"))]
    pub fn container_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `SwiftUI.ScrollGeometry.containerSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "containerSize", set))]
    pub fn set_container_size(&mut self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ScrollGeometry.visibleRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visibleRect"))]
    pub fn visible_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `SwiftUI.ScrollGeometry.bounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounds"))]
    pub fn bounds(&self) -> CgRect {
        match self.absent {}
    }
}
