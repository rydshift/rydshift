// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.TableColumnAlignment`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.TableColumnAlignment")
)]
pub struct TableColumnAlignment {
    pub(crate) absent: Absent,
}

impl Clone for TableColumnAlignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TableColumnAlignment {
    /// `SwiftUI.TableColumnAlignment.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> TableColumnAlignment {
        platform.never()
    }

    /// `SwiftUI.TableColumnAlignment.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "leading"))]
    pub fn leading(platform: Platform) -> TableColumnAlignment {
        platform.never()
    }

    /// `SwiftUI.TableColumnAlignment.center`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "center"))]
    pub fn center(platform: Platform) -> TableColumnAlignment {
        platform.never()
    }

    /// `SwiftUI.TableColumnAlignment.trailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "trailing"))]
    pub fn trailing(platform: Platform) -> TableColumnAlignment {
        platform.never()
    }

    /// `SwiftUI.TableColumnAlignment.numeric`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "numeric"))]
    pub fn numeric(platform: Platform) -> TableColumnAlignment {
        platform.never()
    }

    /// `SwiftUI.TableColumnAlignment.numeric(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "numeric(_:)"))]
    pub fn numeric_locale_numbering_system(
        platform: Platform,
        numbering_system: &LocaleNumberingSystem,
    ) -> TableColumnAlignment {
        let _ = numbering_system;
        platform.never()
    }

    /// `SwiftUI.TableColumnAlignment.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.TableColumnCustomizationBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.TableColumnCustomizationBehavior")
)]
pub struct TableColumnCustomizationBehavior {
    pub(crate) absent: Absent,
}

impl Clone for TableColumnCustomizationBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TableColumnCustomizationBehavior {
    /// `SwiftUI.TableColumnCustomizationBehavior.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> TableColumnCustomizationBehavior {
        platform.never()
    }

    /// `SwiftUI.TableColumnCustomizationBehavior.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> TableColumnCustomizationBehavior {
        platform.never()
    }

    /// `SwiftUI.TableColumnCustomizationBehavior.reorder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "reorder"))]
    pub fn reorder(platform: Platform) -> TableColumnCustomizationBehavior {
        platform.never()
    }

    /// `SwiftUI.TableColumnCustomizationBehavior.resize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "resize"))]
    pub fn resize(platform: Platform) -> TableColumnCustomizationBehavior {
        platform.never()
    }

    /// `SwiftUI.TableColumnCustomizationBehavior.visibility`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "visibility"))]
    pub fn visibility(platform: Platform) -> TableColumnCustomizationBehavior {
        platform.never()
    }

    /// `SwiftUI.TableColumnCustomizationBehavior.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, member: &TableColumnCustomizationBehavior) -> bool {
        let _ = member;
        match self.absent {}
    }

    /// `SwiftUI.TableColumnCustomizationBehavior.union(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "union(_:)"))]
    pub fn union_(
        &self,
        other: &TableColumnCustomizationBehavior,
    ) -> TableColumnCustomizationBehavior {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUI.TableColumnCustomizationBehavior.intersection(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "intersection(_:)"))]
    pub fn intersection(
        &self,
        other: &TableColumnCustomizationBehavior,
    ) -> TableColumnCustomizationBehavior {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUI.TableColumnCustomizationBehavior.symmetricDifference(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "symmetricDifference(_:)"))]
    pub fn symmetric_difference(
        &self,
        other: &TableColumnCustomizationBehavior,
    ) -> TableColumnCustomizationBehavior {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUI.TableColumnCustomizationBehavior.remove(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(_:)"))]
    pub fn remove(
        &mut self,
        member: &TableColumnCustomizationBehavior,
    ) -> Option<TableColumnCustomizationBehavior> {
        let _ = member;
        match self.absent {}
    }
}

impl TableColumnCustomizationBehavior {
    /// `SwiftUI.TableColumnCustomizationBehavior.update(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "update(with:)"))]
    pub fn update(
        &mut self,
        new_member: &TableColumnCustomizationBehavior,
    ) -> Option<TableColumnCustomizationBehavior> {
        let _ = new_member;
        match self.absent {}
    }

    /// `SwiftUI.TableColumnCustomizationBehavior.formUnion(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formUnion(_:)"))]
    pub fn form_union(&mut self, other: &TableColumnCustomizationBehavior) {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUI.TableColumnCustomizationBehavior.formIntersection(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formIntersection(_:)"))]
    pub fn form_intersection(&mut self, other: &TableColumnCustomizationBehavior) {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUI.TableColumnCustomizationBehavior.formSymmetricDifference(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formSymmetricDifference(_:)"))]
    pub fn form_symmetric_difference(&mut self, other: &TableColumnCustomizationBehavior) {
        let _ = other;
        match self.absent {}
    }
}

/// `SwiftUI.TableStyleConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.TableStyleConfiguration")
)]
pub struct TableStyleConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for TableStyleConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.TapGesture`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.TapGesture"))]
pub struct TapGesture {
    pub(crate) absent: Absent,
}

impl Clone for TapGesture {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
