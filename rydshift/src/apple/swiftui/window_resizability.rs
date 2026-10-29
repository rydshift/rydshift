// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.WindowResizability`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.WindowResizability")
)]
pub struct WindowResizability {
    pub(crate) absent: Absent,
}

impl Clone for WindowResizability {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl WindowResizability {
    /// `SwiftUI.WindowResizability.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> WindowResizability {
        platform.never()
    }

    /// Sets `SwiftUI.WindowResizability.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic", set))]
    pub fn set_automatic(platform: Platform, value: &WindowResizability) {
        let _ = value;
        platform.never()
    }

    /// `SwiftUI.WindowResizability.contentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "contentSize"))]
    pub fn content_size(platform: Platform) -> WindowResizability {
        platform.never()
    }

    /// Sets `SwiftUI.WindowResizability.contentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "contentSize", set))]
    pub fn set_content_size(platform: Platform, value: &WindowResizability) {
        let _ = value;
        platform.never()
    }

    /// `SwiftUI.WindowResizability.contentMinSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "contentMinSize"))]
    pub fn content_min_size(platform: Platform) -> WindowResizability {
        platform.never()
    }

    /// Sets `SwiftUI.WindowResizability.contentMinSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "contentMinSize", set)
    )]
    pub fn set_content_min_size(platform: Platform, value: &WindowResizability) {
        let _ = value;
        platform.never()
    }
}

/// `SwiftUI.WindowToolbarFullScreenVisibility`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.WindowToolbarFullScreenVisibility")
)]
pub struct WindowToolbarFullScreenVisibility {
    pub(crate) absent: Absent,
}

impl Clone for WindowToolbarFullScreenVisibility {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl WindowToolbarFullScreenVisibility {
    /// `SwiftUI.WindowToolbarFullScreenVisibility.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> WindowToolbarFullScreenVisibility {
        platform.never()
    }

    /// `SwiftUI.WindowToolbarFullScreenVisibility.visible`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "visible", available = "macOS 15.0")
    )]
    pub fn visible(platform: Platform) -> WindowToolbarFullScreenVisibility {
        platform.never()
    }

    /// `SwiftUI.WindowToolbarFullScreenVisibility.onHover`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "onHover", available = "macOS 15.0")
    )]
    pub fn on_hover(platform: Platform) -> WindowToolbarFullScreenVisibility {
        platform.never()
    }
}

/// `SwiftUI.WritingToolsBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.WritingToolsBehavior")
)]
pub struct WritingToolsBehavior {
    pub(crate) absent: Absent,
}

impl Clone for WritingToolsBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl WritingToolsBehavior {
    /// `SwiftUI.WritingToolsBehavior.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> WritingToolsBehavior {
        platform.never()
    }

    /// `SwiftUI.WritingToolsBehavior.complete`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "complete"))]
    pub fn complete(platform: Platform) -> WritingToolsBehavior {
        platform.never()
    }

    /// `SwiftUI.WritingToolsBehavior.limited`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "limited"))]
    pub fn limited(platform: Platform) -> WritingToolsBehavior {
        platform.never()
    }

    /// `SwiftUI.WritingToolsBehavior.disabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "disabled"))]
    pub fn disabled(platform: Platform) -> WritingToolsBehavior {
        platform.never()
    }

    /// `SwiftUI.WritingToolsBehavior.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUICore.ZStackLayout`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.ZStackLayout"))]
pub struct ZStackLayout {
    pub(crate) absent: Absent,
}

impl Clone for ZStackLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ZStackLayout {
    /// `SwiftUICore.ZStackLayout.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> Alignment {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ZStackLayout.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment", set))]
    pub fn set_alignment(&mut self, value: &Alignment) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ZStackLayout.init(alignment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(alignment:)"))]
    pub fn with_alignment(platform: Platform, alignment: &Alignment) -> ZStackLayout {
        let _ = alignment;
        platform.never()
    }
}

/// `SwiftUI.ZoomNavigationTransition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.ZoomNavigationTransition",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct ZoomNavigationTransition {
    pub(crate) absent: Absent,
}

impl Clone for ZoomNavigationTransition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgPoint {
    /// `CoreFoundation.CGPoint.applying(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "applying(_:)", module = "SwiftUICore")
    )]
    pub fn applying_projection_transform(
        &self,
        platform: Platform,
        m: &ProjectionTransform,
    ) -> CgPoint {
        let _ = m;
        platform.never()
    }
}
