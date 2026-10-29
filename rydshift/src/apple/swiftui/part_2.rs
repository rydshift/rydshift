// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AccessibilitySystemRotor {
    /// `SwiftUI.AccessibilitySystemRotor.tables`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tables"))]
    pub fn tables(platform: Platform) -> AccessibilitySystemRotor {
        platform.never()
    }

    /// `SwiftUI.AccessibilitySystemRotor.lists`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lists"))]
    pub fn lists(platform: Platform) -> AccessibilitySystemRotor {
        platform.never()
    }

    /// `SwiftUI.AccessibilitySystemRotor.landmarks`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "landmarks"))]
    pub fn landmarks(platform: Platform) -> AccessibilitySystemRotor {
        platform.never()
    }
}

/// `SwiftUI.AccessibilityTechnologies`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AccessibilityTechnologies")
)]
pub struct AccessibilityTechnologies {
    pub(crate) absent: Absent,
}

impl Clone for AccessibilityTechnologies {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AccessibilityTechnologies {
    /// `SwiftUI.AccessibilityTechnologies.voiceOver`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "voiceOver"))]
    pub fn voice_over(platform: Platform) -> AccessibilityTechnologies {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTechnologies.switchControl`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "switchControl"))]
    pub fn switch_control(platform: Platform) -> AccessibilityTechnologies {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTechnologies.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> AccessibilityTechnologies {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTechnologies.union(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "union(_:)"))]
    pub fn union_(&self, other: &AccessibilityTechnologies) -> AccessibilityTechnologies {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUI.AccessibilityTechnologies.formUnion(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formUnion(_:)"))]
    pub fn form_union(&mut self, other: &AccessibilityTechnologies) {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUI.AccessibilityTechnologies.intersection(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "intersection(_:)"))]
    pub fn intersection(&self, other: &AccessibilityTechnologies) -> AccessibilityTechnologies {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUI.AccessibilityTechnologies.formIntersection(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formIntersection(_:)"))]
    pub fn form_intersection(&mut self, other: &AccessibilityTechnologies) {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUI.AccessibilityTechnologies.symmetricDifference(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "symmetricDifference(_:)"))]
    pub fn symmetric_difference(
        &self,
        other: &AccessibilityTechnologies,
    ) -> AccessibilityTechnologies {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUI.AccessibilityTechnologies.formSymmetricDifference(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formSymmetricDifference(_:)"))]
    pub fn form_symmetric_difference(&mut self, other: &AccessibilityTechnologies) {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUI.AccessibilityTechnologies.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, member: &AccessibilityTechnologies) -> bool {
        let _ = member;
        match self.absent {}
    }
}

impl AccessibilityTechnologies {
    /// `SwiftUI.AccessibilityTechnologies.remove(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(_:)"))]
    pub fn remove(
        &mut self,
        member: &AccessibilityTechnologies,
    ) -> Option<AccessibilityTechnologies> {
        let _ = member;
        match self.absent {}
    }

    /// `SwiftUI.AccessibilityTechnologies.update(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "update(with:)"))]
    pub fn update(
        &mut self,
        new_member: &AccessibilityTechnologies,
    ) -> Option<AccessibilityTechnologies> {
        let _ = new_member;
        match self.absent {}
    }
}

/// `SwiftUICore.AccessibilityTextContentType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.AccessibilityTextContentType")
)]
pub struct AccessibilityTextContentType {
    pub(crate) absent: Absent,
}

impl Clone for AccessibilityTextContentType {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AccessibilityTextContentType {
    /// `SwiftUICore.AccessibilityTextContentType.plain`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "plain"))]
    pub fn plain(platform: Platform) -> AccessibilityTextContentType {
        platform.never()
    }

    /// `SwiftUICore.AccessibilityTextContentType.console`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "console"))]
    pub fn console(platform: Platform) -> AccessibilityTextContentType {
        platform.never()
    }

    /// `SwiftUICore.AccessibilityTextContentType.fileSystem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileSystem"))]
    pub fn file_system(platform: Platform) -> AccessibilityTextContentType {
        platform.never()
    }

    /// `SwiftUICore.AccessibilityTextContentType.messaging`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "messaging"))]
    pub fn messaging(platform: Platform) -> AccessibilityTextContentType {
        platform.never()
    }

    /// `SwiftUICore.AccessibilityTextContentType.narrative`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "narrative"))]
    pub fn narrative(platform: Platform) -> AccessibilityTextContentType {
        platform.never()
    }

    /// `SwiftUICore.AccessibilityTextContentType.sourceCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sourceCode"))]
    pub fn source_code(platform: Platform) -> AccessibilityTextContentType {
        platform.never()
    }

    /// `SwiftUICore.AccessibilityTextContentType.spreadsheet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "spreadsheet"))]
    pub fn spreadsheet(platform: Platform) -> AccessibilityTextContentType {
        platform.never()
    }

    /// `SwiftUICore.AccessibilityTextContentType.wordProcessing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "wordProcessing"))]
    pub fn word_processing(platform: Platform) -> AccessibilityTextContentType {
        platform.never()
    }
}

/// `SwiftUICore.AccessibilityTraits`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.AccessibilityTraits")
)]
pub struct AccessibilityTraits {
    pub(crate) absent: Absent,
}

impl Clone for AccessibilityTraits {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
