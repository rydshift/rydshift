// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.ContainerBackgroundPlacement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ContainerBackgroundPlacement")
)]
pub struct ContainerBackgroundPlacement {
    pub(crate) absent: Absent,
}

impl Clone for ContainerBackgroundPlacement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ContainerBackgroundPlacement {
    /// `SwiftUI.ContainerBackgroundPlacement.window`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "window", available = "macOS 15.0")
    )]
    pub fn window(platform: Platform) -> ContainerBackgroundPlacement {
        platform.never()
    }

    /// `SwiftUI.ContainerBackgroundPlacement.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.ContainerBackgroundPlacement.navigation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "navigation",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn navigation(platform: Platform) -> ContainerBackgroundPlacement {
        platform.never()
    }

    /// `SwiftUI.ContainerBackgroundPlacement.navigationSplitView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "navigationSplitView",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn navigation_split_view(platform: Platform) -> ContainerBackgroundPlacement {
        platform.never()
    }
}

/// `SwiftUICore.ContainerRelativeShape`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.ContainerRelativeShape")
)]
pub struct ContainerRelativeShape {
    pub(crate) absent: Absent,
}

impl Clone for ContainerRelativeShape {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ContainerRelativeShape {
    /// `SwiftUICore.ContainerRelativeShape.path(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "path(in:)"))]
    pub fn path(&self, rect: CgRect) -> Path {
        let _ = rect;
        match self.absent {}
    }

    /// `SwiftUICore.ContainerRelativeShape.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> ContainerRelativeShape {
        platform.never()
    }
}

/// `SwiftUICore.ContainerValues`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.ContainerValues")
)]
pub struct ContainerValues {
    pub(crate) absent: Absent,
}

impl Clone for ContainerValues {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.ContentMarginPlacement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ContentMarginPlacement")
)]
pub struct ContentMarginPlacement {
    pub(crate) absent: Absent,
}

impl Clone for ContentMarginPlacement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ContentMarginPlacement {
    /// `SwiftUI.ContentMarginPlacement.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> ContentMarginPlacement {
        platform.never()
    }

    /// `SwiftUI.ContentMarginPlacement.scrollContent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "scrollContent"))]
    pub fn scroll_content(platform: Platform) -> ContentMarginPlacement {
        platform.never()
    }

    /// `SwiftUI.ContentMarginPlacement.scrollIndicators`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "scrollIndicators"))]
    pub fn scroll_indicators(platform: Platform) -> ContentMarginPlacement {
        platform.never()
    }
}

/// `SwiftUICore.ContentMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUICore.ContentMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ContentMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fit"))]
    Fit,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fill"))]
    Fill,
}

/// `SwiftUICore.ContentShapeKinds`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.ContentShapeKinds")
)]
pub struct ContentShapeKinds {
    pub(crate) absent: Absent,
}

impl Clone for ContentShapeKinds {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
