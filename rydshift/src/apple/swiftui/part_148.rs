// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl WindowPlacement {
    /// `SwiftUI.WindowPlacement.init(_:size:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(_:size:)", available = "macOS 15.0")
    )]
    pub fn with_size_option_cg_point(
        platform: Platform,
        position: Option<CgPoint>,
        size: Option<CgSize>,
    ) -> WindowPlacement {
        let _ = (position, size);
        platform.never()
    }

    /// `SwiftUI.WindowPlacement.init(x:y:width:height:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(x:y:width:height:)",
            available = "macOS 15.0",
            measured = "x",
            measured = "y",
            measured = "width",
            measured = "height"
        )
    )]
    pub fn with_x_y_width_height(
        platform: Platform,
        x: Option<f64>,
        y: Option<f64>,
        width: Option<f64>,
        height: Option<f64>,
    ) -> WindowPlacement {
        let _ = (x, y, width, height);
        platform.never()
    }

    /// `SwiftUI.WindowPlacement.init(_:size:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(_:size:)", available = "macOS 15.0")
    )]
    pub fn with_size_unit_point(
        platform: Platform,
        position: &UnitPoint,
        size: Option<CgSize>,
    ) -> WindowPlacement {
        let _ = (position, size);
        platform.never()
    }

    /// `SwiftUI.WindowPlacement.init(_:width:height:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(_:width:height:)",
            available = "macOS 15.0",
            measured = "width",
            measured = "height"
        )
    )]
    pub fn with_width_height(
        platform: Platform,
        position: &UnitPoint,
        width: Option<f64>,
        height: Option<f64>,
    ) -> WindowPlacement {
        let _ = (position, width, height);
        platform.never()
    }
}

/// `SwiftUI.WindowPlacementContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.WindowPlacementContext", available = "macOS 15.0")
)]
pub struct WindowPlacementContext {
    pub(crate) absent: Absent,
}

impl Clone for WindowPlacementContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl WindowPlacementContext {
    /// `SwiftUI.WindowPlacementContext.defaultDisplay`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "defaultDisplay", available = "macOS 15.0")
    )]
    pub fn default_display(&self) -> DisplayProxy {
        match self.absent {}
    }
}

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

/// `SwiftUI.WindowVisibilityToggle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.WindowVisibilityToggle", available = "macOS 15.0")
)]
pub struct WindowVisibilityToggle<Label: View> {
    pub(crate) absent: Absent,
    label: PhantomData<Label>,
}

impl<Label: View> Clone for WindowVisibilityToggle<Label> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.label;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.WindowVisibilityToggle` to `SwiftUI.View`.
impl<Label: View> View for WindowVisibilityToggle<Label> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.label);
        main.never::<SomeView>()
    }
}
