// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AccessibilitySystemRotor {
    /// `SwiftUI.AccessibilitySystemRotor.links(visited:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "links(visited:)"))]
    pub fn links_visited(platform: Platform, visited: bool) -> AccessibilitySystemRotor {
        let _ = visited;
        platform.never()
    }

    /// `SwiftUI.AccessibilitySystemRotor.links`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "links"))]
    pub fn links(platform: Platform) -> AccessibilitySystemRotor {
        platform.never()
    }

    /// `SwiftUI.AccessibilitySystemRotor.headings(level:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "headings(level:)"))]
    pub fn headings_level(
        platform: Platform,
        level: AccessibilityHeadingLevel,
    ) -> AccessibilitySystemRotor {
        let _ = level;
        platform.never()
    }

    /// `SwiftUI.AccessibilitySystemRotor.headings`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "headings"))]
    pub fn headings(platform: Platform) -> AccessibilitySystemRotor {
        platform.never()
    }

    /// `SwiftUI.AccessibilitySystemRotor.boldText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "boldText"))]
    pub fn bold_text(platform: Platform) -> AccessibilitySystemRotor {
        platform.never()
    }

    /// `SwiftUI.AccessibilitySystemRotor.italicText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "italicText"))]
    pub fn italic_text(platform: Platform) -> AccessibilitySystemRotor {
        platform.never()
    }

    /// `SwiftUI.AccessibilitySystemRotor.underlineText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "underlineText"))]
    pub fn underline_text(platform: Platform) -> AccessibilitySystemRotor {
        platform.never()
    }

    /// `SwiftUI.AccessibilitySystemRotor.misspelledWords`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "misspelledWords"))]
    pub fn misspelled_words(platform: Platform) -> AccessibilitySystemRotor {
        platform.never()
    }

    /// `SwiftUI.AccessibilitySystemRotor.images`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "images"))]
    pub fn images(platform: Platform) -> AccessibilitySystemRotor {
        platform.never()
    }

    /// `SwiftUI.AccessibilitySystemRotor.textFields`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "textFields"))]
    pub fn text_fields(platform: Platform) -> AccessibilitySystemRotor {
        platform.never()
    }
}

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

/// `SwiftUI.AccessibilityTextContentType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AccessibilityTextContentType")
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
