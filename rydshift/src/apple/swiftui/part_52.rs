// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl GridItem {
    /// `SwiftUI.GridItem.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> Option<Alignment> {
        match self.absent {}
    }

    /// Sets `SwiftUI.GridItem.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment", set))]
    pub fn set_alignment(&mut self, value: Option<&Alignment>) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUI.GridLayout`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.GridLayout"))]
pub struct GridLayout {
    pub(crate) absent: Absent,
}

impl Clone for GridLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GridLayout {
    /// `SwiftUI.GridLayout.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> Alignment {
        match self.absent {}
    }

    /// Sets `SwiftUI.GridLayout.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment", set))]
    pub fn set_alignment(&mut self, value: &Alignment) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.GridLayout.makeCache(subviews:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeCache(subviews:)"))]
    pub fn make_cache(&self, subviews: &LayoutSubviews) -> GridLayoutCache {
        let _ = subviews;
        match self.absent {}
    }
}

/// `SwiftUI.GridLayout.Cache`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.GridLayout.Cache"))]
pub struct GridLayoutCache {
    pub(crate) absent: Absent,
}

impl Clone for GridLayoutCache {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.GroupBoxStyleConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GroupBoxStyleConfiguration")
)]
pub struct GroupBoxStyleConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for GroupBoxStyleConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GroupBoxStyleConfiguration {
    /// `SwiftUI.GroupBoxStyleConfiguration.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label"))]
    pub fn label(&self) -> GroupBoxStyleConfigurationLabel {
        match self.absent {}
    }

    /// `SwiftUI.GroupBoxStyleConfiguration.content`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "content"))]
    pub fn content(&self) -> GroupBoxStyleConfigurationContent {
        match self.absent {}
    }
}

/// `SwiftUI.GroupBoxStyleConfiguration.Content`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GroupBoxStyleConfiguration.Content")
)]
pub struct GroupBoxStyleConfigurationContent {
    pub(crate) absent: Absent,
}

impl Clone for GroupBoxStyleConfigurationContent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.GroupBoxStyleConfiguration.Label`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GroupBoxStyleConfiguration.Label")
)]
pub struct GroupBoxStyleConfigurationLabel {
    pub(crate) absent: Absent,
}

impl Clone for GroupBoxStyleConfigurationLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.GroupedFormStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.GroupedFormStyle"))]
pub struct GroupedFormStyle {
    pub(crate) absent: Absent,
}

impl Clone for GroupedFormStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GroupedFormStyle {
    /// `SwiftUI.GroupedFormStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> GroupedFormStyle {
        platform.never()
    }
}

/// `SwiftUI.GroupedListStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.GroupedListStyle",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct GroupedListStyle {
    pub(crate) absent: Absent,
}

impl Clone for GroupedListStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GroupedListStyle {
    /// `SwiftUI.GroupedListStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> GroupedListStyle {
        platform.never()
    }
}

/// `SwiftUI.GroupedTabViewStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GroupedTabViewStyle", available = "macOS 15.0")
)]
pub struct GroupedTabViewStyle {
    pub(crate) absent: Absent,
}

impl Clone for GroupedTabViewStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GroupedTabViewStyle {
    /// `SwiftUI.GroupedTabViewStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> GroupedTabViewStyle {
        platform.never()
    }
}
