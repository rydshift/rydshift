// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiLocalizedIndexedCollation {
    /// `UIKit.UILocalizedIndexedCollation.current()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "current()"))]
    pub fn current(main: MainThread) -> UiLocalizedIndexedCollation {
        main.never()
    }

    /// `UIKit.UILocalizedIndexedCollation.sectionTitles`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sectionTitles"))]
    pub fn section_titles(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `UIKit.UILocalizedIndexedCollation.sectionIndexTitles`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sectionIndexTitles"))]
    pub fn section_index_titles(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `UIKit.UILocalizedIndexedCollation.section(forSectionIndexTitle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "section(forSectionIndexTitle:)")
    )]
    pub fn section(&self, index_title_index: isize) -> isize {
        let _ = index_title_index;
        match self.absent {}
    }

    /// `UIKit.UILocalizedIndexedCollation.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiLocalizedIndexedCollation {
        main.never()
    }
}

/// `UIKit.UILongPressGestureRecognizer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UILongPressGestureRecognizer", main_actor)
)]
pub struct UiLongPressGestureRecognizer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiLongPressGestureRecognizer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiLongPressGestureRecognizer {
    /// The value as a `UIKit.UIGestureRecognizer`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_gesture_recognizer(&self) -> UiGestureRecognizer {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UILongPressGestureRecognizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiLongPressGestureRecognizer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiLongPressGestureRecognizer) -> bool {
        let _ = other;
        match self.absent {}
    }
}
