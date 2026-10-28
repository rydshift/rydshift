// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTextSelectionNavigation.LayoutOrientation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSTextSelectionNavigation.LayoutOrientation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTextSelectionNavigationLayoutOrientation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "horizontal"))]
    Horizontal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "vertical"))]
    Vertical,
}

/// `AppKit.NSTextSelectionNavigation.Modifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSTextSelectionNavigation.Modifier")
)]
pub struct NsTextSelectionNavigationModifier {
    pub(crate) absent: Absent,
}

impl Clone for NsTextSelectionNavigationModifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextSelectionNavigationModifier {
    /// `AppKit.NSTextSelectionNavigation.Modifier.extend`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "extend"))]
    pub fn extend(platform: Platform) -> NsTextSelectionNavigationModifier {
        platform.never()
    }

    /// `AppKit.NSTextSelectionNavigation.Modifier.visual`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "visual"))]
    pub fn visual(platform: Platform) -> NsTextSelectionNavigationModifier {
        platform.never()
    }

    /// `AppKit.NSTextSelectionNavigation.Modifier.multiple`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "multiple"))]
    pub fn multiple(platform: Platform) -> NsTextSelectionNavigationModifier {
        platform.never()
    }
}

/// `AppKit.NSTextSelectionNavigation.WritingDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSTextSelectionNavigation.WritingDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTextSelectionNavigationWritingDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leftToRight"))]
    LeftToRight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rightToLeft"))]
    RightToLeft,
}

/// `AppKit.NSTextStorage`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTextStorage"))]
pub struct NsTextStorage {
    pub(crate) absent: Absent,
}

impl Clone for NsTextStorage {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextStorage {
    /// The value as a `Foundation.NSMutableAttributedString`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_mutable_attributed_string(&self) -> NsMutableAttributedString {
        match self.absent {}
    }

    /// The value as a `Foundation.NSAttributedString`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_attributed_string(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextStorage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextStorage> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextStorage) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextStorage {
    /// `AppKit.NSTextStorage.layoutManagers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutManagers"))]
    pub fn layout_managers(&self) -> Vec<NsLayoutManager> {
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.addLayoutManager(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addLayoutManager(_:)"))]
    pub fn add_layout_manager(&self, a_layout_manager: &NsLayoutManager) {
        let _ = a_layout_manager;
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.removeLayoutManager(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeLayoutManager(_:)"))]
    pub fn remove_layout_manager(&self, a_layout_manager: &NsLayoutManager) {
        let _ = a_layout_manager;
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.editedMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "editedMask"))]
    pub fn edited_mask(&self) -> NsTextStorageEditActions {
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.editedRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "editedRange"))]
    pub fn edited_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.changeInLength`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "changeInLength"))]
    pub fn change_in_length(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.edited(_:range:changeInLength:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "edited(_:range:changeInLength:)")
    )]
    pub fn edited(
        &self,
        edited_mask: &NsTextStorageEditActions,
        edited_range: NsRange,
        delta: isize,
    ) {
        let _ = (edited_mask, edited_range, delta);
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.processEditing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "processEditing()"))]
    pub fn process_editing(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.fixesAttributesLazily`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fixesAttributesLazily"))]
    pub fn fixes_attributes_lazily(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.invalidateAttributes(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidateAttributes(in:)"))]
    pub fn invalidate_attributes(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }
}
