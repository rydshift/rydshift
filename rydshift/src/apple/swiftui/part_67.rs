// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NavigationControlGroupStyle {
    /// `SwiftUI.NavigationControlGroupStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NavigationControlGroupStyle {
        platform.never()
    }
}

/// `SwiftUI.NavigationLinkPickerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.NavigationLinkPickerStyle",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct NavigationLinkPickerStyle {
    pub(crate) absent: Absent,
}

impl Clone for NavigationLinkPickerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NavigationLinkPickerStyle {
    /// `SwiftUI.NavigationLinkPickerStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NavigationLinkPickerStyle {
        platform.never()
    }
}

/// `SwiftUI.NavigationPath`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.NavigationPath"))]
pub struct NavigationPath {
    pub(crate) absent: Absent,
}

impl Clone for NavigationPath {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NavigationPath {
    /// `SwiftUI.NavigationPath.count`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count"))]
    pub fn count(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.NavigationPath.isEmpty`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEmpty"))]
    pub fn is_empty(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUI.NavigationPath.codable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "codable"))]
    pub fn codable(&self) -> Option<NavigationPathCodableRepresentation> {
        match self.absent {}
    }

    /// `SwiftUI.NavigationPath.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NavigationPath {
        platform.never()
    }

    /// `SwiftUI.NavigationPath.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_navigation_path_codable_representation(
        platform: Platform,
        codable: &NavigationPathCodableRepresentation,
    ) -> NavigationPath {
        let _ = codable;
        platform.never()
    }

    /// `SwiftUI.NavigationPath.removeLast(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeLast(_:)"))]
    pub fn remove_last(&mut self, k: isize) {
        let _ = k;
        match self.absent {}
    }
}

/// `SwiftUI.NavigationPath.CodableRepresentation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.NavigationPath.CodableRepresentation")
)]
pub struct NavigationPathCodableRepresentation {
    pub(crate) absent: Absent,
}

impl Clone for NavigationPathCodableRepresentation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.NavigationSplitViewColumn`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.NavigationSplitViewColumn")
)]
pub struct NavigationSplitViewColumn {
    pub(crate) absent: Absent,
}

impl Clone for NavigationSplitViewColumn {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NavigationSplitViewColumn {
    /// `SwiftUI.NavigationSplitViewColumn.sidebar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sidebar"))]
    pub fn sidebar(platform: Platform) -> NavigationSplitViewColumn {
        platform.never()
    }

    /// `SwiftUI.NavigationSplitViewColumn.content`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "content"))]
    pub fn content(platform: Platform) -> NavigationSplitViewColumn {
        platform.never()
    }

    /// `SwiftUI.NavigationSplitViewColumn.detail`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "detail"))]
    pub fn detail(platform: Platform) -> NavigationSplitViewColumn {
        platform.never()
    }

    /// `SwiftUI.NavigationSplitViewColumn.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.NavigationSplitViewStyleConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.NavigationSplitViewStyleConfiguration")
)]
pub struct NavigationSplitViewStyleConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for NavigationSplitViewStyleConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.NavigationSplitViewVisibility`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.NavigationSplitViewVisibility")
)]
pub struct NavigationSplitViewVisibility {
    pub(crate) absent: Absent,
}

impl Clone for NavigationSplitViewVisibility {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NavigationSplitViewVisibility {
    /// `SwiftUI.NavigationSplitViewVisibility.detailOnly`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "detailOnly"))]
    pub fn detail_only(platform: Platform) -> NavigationSplitViewVisibility {
        platform.never()
    }

    /// `SwiftUI.NavigationSplitViewVisibility.doubleColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "doubleColumn"))]
    pub fn double_column(platform: Platform) -> NavigationSplitViewVisibility {
        platform.never()
    }

    /// `SwiftUI.NavigationSplitViewVisibility.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> NavigationSplitViewVisibility {
        platform.never()
    }

    /// `SwiftUI.NavigationSplitViewVisibility.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> NavigationSplitViewVisibility {
        platform.never()
    }
}
