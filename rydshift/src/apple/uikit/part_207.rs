// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiListSeparatorConfiguration {
    /// `UIKit.UIListSeparatorConfiguration.topSeparatorVisibility`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topSeparatorVisibility"))]
    pub fn top_separator_visibility(&self) -> UiListSeparatorConfigurationVisibility {
        match self.absent {}
    }

    /// Sets `UIKit.UIListSeparatorConfiguration.topSeparatorVisibility`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "topSeparatorVisibility", set)
    )]
    pub fn set_top_separator_visibility(&mut self, value: UiListSeparatorConfigurationVisibility) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListSeparatorConfiguration.bottomSeparatorVisibility`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomSeparatorVisibility"))]
    pub fn bottom_separator_visibility(&self) -> UiListSeparatorConfigurationVisibility {
        match self.absent {}
    }

    /// Sets `UIKit.UIListSeparatorConfiguration.bottomSeparatorVisibility`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "bottomSeparatorVisibility", set)
    )]
    pub fn set_bottom_separator_visibility(
        &mut self,
        value: UiListSeparatorConfigurationVisibility,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListSeparatorConfiguration.automaticInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automaticInsets"))]
    pub fn automatic_insets(platform: Platform) -> NsDirectionalEdgeInsets {
        platform.never()
    }

    /// `UIKit.UIListSeparatorConfiguration.topSeparatorInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topSeparatorInsets"))]
    pub fn top_separator_insets(&self) -> NsDirectionalEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UIListSeparatorConfiguration.topSeparatorInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topSeparatorInsets", set))]
    pub fn set_top_separator_insets(&mut self, value: &NsDirectionalEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListSeparatorConfiguration.bottomSeparatorInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomSeparatorInsets"))]
    pub fn bottom_separator_insets(&self) -> NsDirectionalEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UIListSeparatorConfiguration.bottomSeparatorInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "bottomSeparatorInsets", set)
    )]
    pub fn set_bottom_separator_insets(&mut self, value: &NsDirectionalEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListSeparatorConfiguration.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color"))]
    pub fn color(&self) -> UiColor {
        match self.absent {}
    }
}

impl UiListSeparatorConfiguration {
    /// Sets `UIKit.UIListSeparatorConfiguration.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color", set))]
    pub fn set_color(&mut self, value: &UiColor) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListSeparatorConfiguration.multipleSelectionColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "multipleSelectionColor"))]
    pub fn multiple_selection_color(&self) -> UiColor {
        match self.absent {}
    }

    /// Sets `UIKit.UIListSeparatorConfiguration.multipleSelectionColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "multipleSelectionColor", set)
    )]
    pub fn set_multiple_selection_color(&mut self, value: &UiColor) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListSeparatorConfiguration.visualEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visualEffect"))]
    pub fn visual_effect(&self) -> Option<UiVisualEffect> {
        match self.absent {}
    }

    /// Sets `UIKit.UIListSeparatorConfiguration.visualEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visualEffect", set))]
    pub fn set_visual_effect(&mut self, value: Option<&UiVisualEffect>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListSeparatorConfiguration.init(listAppearance:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(listAppearance:)"))]
    pub fn with_list_appearance(
        platform: Platform,
        list_appearance: UiCollectionLayoutListConfigurationAppearance,
    ) -> UiListSeparatorConfiguration {
        let _ = list_appearance;
        platform.never()
    }

    /// `UIKit.UIListSeparatorConfiguration.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIListSeparatorConfiguration.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIListSeparatorConfiguration.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `UIKit.UIListSeparatorConfiguration.Visibility`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIListSeparatorConfiguration.Visibility")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiListSeparatorConfigurationVisibility {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "visible"))]
    Visible,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "hidden"))]
    Hidden,
}

/// `UIKit.UILocalizedIndexedCollation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UILocalizedIndexedCollation", main_actor)
)]
pub struct UiLocalizedIndexedCollation {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiLocalizedIndexedCollation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiLocalizedIndexedCollation {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UILocalizedIndexedCollation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiLocalizedIndexedCollation> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiLocalizedIndexedCollation) -> bool {
        let _ = other;
        match self.absent {}
    }
}
