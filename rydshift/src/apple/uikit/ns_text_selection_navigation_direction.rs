// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.NSTextSelectionNavigation.Direction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.NSTextSelectionNavigation.Direction")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextSelectionNavigationDirection(pub isize);

impl NsTextSelectionNavigationDirection {
    /// `UIKit.NSTextSelectionNavigation.Direction.forward`.
    pub const FORWARD: NsTextSelectionNavigationDirection = NsTextSelectionNavigationDirection(0);

    /// `UIKit.NSTextSelectionNavigation.Direction.backward`.
    pub const BACKWARD: NsTextSelectionNavigationDirection = NsTextSelectionNavigationDirection(1);

    /// `UIKit.NSTextSelectionNavigation.Direction.right`.
    pub const RIGHT: NsTextSelectionNavigationDirection = NsTextSelectionNavigationDirection(2);

    /// `UIKit.NSTextSelectionNavigation.Direction.left`.
    pub const LEFT: NsTextSelectionNavigationDirection = NsTextSelectionNavigationDirection(3);

    /// `UIKit.NSTextSelectionNavigation.Direction.up`.
    pub const UP: NsTextSelectionNavigationDirection = NsTextSelectionNavigationDirection(4);

    /// `UIKit.NSTextSelectionNavigation.Direction.down`.
    pub const DOWN: NsTextSelectionNavigationDirection = NsTextSelectionNavigationDirection(5);
}

/// `UIKit.NSTextSelectionNavigation.LayoutOrientation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.NSTextSelectionNavigation.LayoutOrientation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextSelectionNavigationLayoutOrientation(pub isize);

impl NsTextSelectionNavigationLayoutOrientation {
    /// `UIKit.NSTextSelectionNavigation.LayoutOrientation.horizontal`.
    pub const HORIZONTAL: NsTextSelectionNavigationLayoutOrientation =
        NsTextSelectionNavigationLayoutOrientation(0);

    /// `UIKit.NSTextSelectionNavigation.LayoutOrientation.vertical`.
    pub const VERTICAL: NsTextSelectionNavigationLayoutOrientation =
        NsTextSelectionNavigationLayoutOrientation(1);
}

/// `UIKit.NSTextSelectionNavigation.Modifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.NSTextSelectionNavigation.Modifier", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextSelectionNavigationModifier(pub usize);

impl std::ops::BitOr for NsTextSelectionNavigationModifier {
    type Output = NsTextSelectionNavigationModifier;

    fn bitor(self, other: NsTextSelectionNavigationModifier) -> NsTextSelectionNavigationModifier {
        NsTextSelectionNavigationModifier(self.0 | other.0)
    }
}

impl NsTextSelectionNavigationModifier {
    /// `UIKit.NSTextSelectionNavigation.Modifier.extend`.
    pub const EXTEND: NsTextSelectionNavigationModifier = NsTextSelectionNavigationModifier(1);

    /// `UIKit.NSTextSelectionNavigation.Modifier.visual`.
    pub const VISUAL: NsTextSelectionNavigationModifier = NsTextSelectionNavigationModifier(2);

    /// `UIKit.NSTextSelectionNavigation.Modifier.multiple`.
    pub const MULTIPLE: NsTextSelectionNavigationModifier = NsTextSelectionNavigationModifier(4);
}

/// `UIKit.NSTextSelectionNavigation.WritingDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.NSTextSelectionNavigation.WritingDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextSelectionNavigationWritingDirection(pub isize);

impl NsTextSelectionNavigationWritingDirection {
    /// `UIKit.NSTextSelectionNavigation.WritingDirection.leftToRight`.
    pub const LEFT_TO_RIGHT: NsTextSelectionNavigationWritingDirection =
        NsTextSelectionNavigationWritingDirection(0);

    /// `UIKit.NSTextSelectionNavigation.WritingDirection.rightToLeft`.
    pub const RIGHT_TO_LEFT: NsTextSelectionNavigationWritingDirection =
        NsTextSelectionNavigationWritingDirection(1);
}

/// `UIKit.NSTextStorage`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSTextStorage"))]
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

    /// The value, where `object` is a `UIKit.NSTextStorage`.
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
    /// `UIKit.NSTextStorage.layoutManagers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutManagers"))]
    pub fn layout_managers(&self) -> Vec<NsLayoutManager> {
        match self.absent {}
    }

    /// `UIKit.NSTextStorage.addLayoutManager(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addLayoutManager(_:)"))]
    pub fn add_layout_manager(&self, a_layout_manager: &NsLayoutManager) {
        let _ = a_layout_manager;
        match self.absent {}
    }

    /// `UIKit.NSTextStorage.removeLayoutManager(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeLayoutManager(_:)"))]
    pub fn remove_layout_manager(&self, a_layout_manager: &NsLayoutManager) {
        let _ = a_layout_manager;
        match self.absent {}
    }

    /// `UIKit.NSTextStorage.editedMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "editedMask"))]
    pub fn edited_mask(&self) -> NsTextStorageEditActions {
        match self.absent {}
    }

    /// `UIKit.NSTextStorage.editedRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "editedRange"))]
    pub fn edited_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `UIKit.NSTextStorage.changeInLength`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "changeInLength"))]
    pub fn change_in_length(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.NSTextStorage.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsTextStorageDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextStorage.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsTextStorageDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextStorage.edited(_:range:changeInLength:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "edited(_:range:changeInLength:)")
    )]
    pub fn edited(
        &self,
        edited_mask: NsTextStorageEditActions,
        edited_range: NsRange,
        delta: isize,
    ) {
        let _ = (edited_mask, edited_range, delta);
        match self.absent {}
    }

    /// `UIKit.NSTextStorage.processEditing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "processEditing()"))]
    pub fn process_editing(&self) {
        match self.absent {}
    }
}
