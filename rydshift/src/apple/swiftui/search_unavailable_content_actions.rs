// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.SearchUnavailableContent.Actions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SearchUnavailableContent.Actions")
)]
pub struct SearchUnavailableContentActions {
    pub(crate) absent: Absent,
}

impl Clone for SearchUnavailableContentActions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.SearchUnavailableContent.Description`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SearchUnavailableContent.Description")
)]
pub struct SearchUnavailableContentDescription {
    pub(crate) absent: Absent,
}

impl Clone for SearchUnavailableContentDescription {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.SearchUnavailableContent.Label`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SearchUnavailableContent.Label")
)]
pub struct SearchUnavailableContentLabel {
    pub(crate) absent: Absent,
}

impl Clone for SearchUnavailableContentLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUICore.SectionCollection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.SectionCollection")
)]
pub struct SectionCollection {
    pub(crate) absent: Absent,
}

impl Clone for SectionCollection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SectionCollection {
    /// `SwiftUICore.SectionCollection.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get(&self, index: isize) -> SectionConfiguration {
        let _ = index;
        match self.absent {}
    }

    /// `SwiftUICore.SectionCollection.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUICore.SectionCollection.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUICore.SectionConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.SectionConfiguration")
)]
pub struct SectionConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for SectionConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SectionConfiguration {
    /// `SwiftUICore.SectionConfiguration.actions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "actions", module = "SwiftUI")
    )]
    pub fn actions(&self) -> SectionConfigurationActions {
        match self.absent {}
    }

    /// `SwiftUICore.SectionConfiguration.id`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "id"))]
    pub fn id(&self) -> SectionConfigurationId {
        match self.absent {}
    }

    /// `SwiftUICore.SectionConfiguration.containerValues`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "containerValues"))]
    pub fn container_values(&self) -> ContainerValues {
        match self.absent {}
    }

    /// `SwiftUICore.SectionConfiguration.header`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "header"))]
    pub fn header(&self) -> SubviewsCollection {
        match self.absent {}
    }

    /// `SwiftUICore.SectionConfiguration.footer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "footer"))]
    pub fn footer(&self) -> SubviewsCollection {
        match self.absent {}
    }

    /// `SwiftUICore.SectionConfiguration.content`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "content"))]
    pub fn content(&self) -> SubviewsCollection {
        match self.absent {}
    }
}

/// `SwiftUICore.SectionConfiguration.Actions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.SectionConfiguration.Actions")
)]
pub struct SectionConfigurationActions {
    pub(crate) absent: Absent,
}

impl Clone for SectionConfigurationActions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUICore.SectionConfiguration.ID`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.SectionConfiguration.ID")
)]
pub struct SectionConfigurationId {
    pub(crate) absent: Absent,
}

impl Clone for SectionConfigurationId {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SectionConfigurationId {
    /// `SwiftUICore.SectionConfiguration.ID.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.SegmentedPickerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SegmentedPickerStyle")
)]
pub struct SegmentedPickerStyle {
    pub(crate) absent: Absent,
}

impl Clone for SegmentedPickerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SegmentedPickerStyle {
    /// `SwiftUI.SegmentedPickerStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> SegmentedPickerStyle {
        platform.never()
    }
}

/// `SwiftUI.SelectionShapeStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SelectionShapeStyle")
)]
pub struct SelectionShapeStyle {
    pub(crate) absent: Absent,
}

impl Clone for SelectionShapeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
