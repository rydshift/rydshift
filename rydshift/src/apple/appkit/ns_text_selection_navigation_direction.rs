// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTextSelectionNavigation.Direction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTextSelectionNavigation.Direction")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextSelectionNavigationDirection(pub isize);

impl NsTextSelectionNavigationDirection {
    /// `AppKit.NSTextSelectionNavigation.Direction.forward`.
    pub const FORWARD: NsTextSelectionNavigationDirection = NsTextSelectionNavigationDirection(0);

    /// `AppKit.NSTextSelectionNavigation.Direction.backward`.
    pub const BACKWARD: NsTextSelectionNavigationDirection = NsTextSelectionNavigationDirection(1);

    /// `AppKit.NSTextSelectionNavigation.Direction.right`.
    pub const RIGHT: NsTextSelectionNavigationDirection = NsTextSelectionNavigationDirection(2);

    /// `AppKit.NSTextSelectionNavigation.Direction.left`.
    pub const LEFT: NsTextSelectionNavigationDirection = NsTextSelectionNavigationDirection(3);

    /// `AppKit.NSTextSelectionNavigation.Direction.up`.
    pub const UP: NsTextSelectionNavigationDirection = NsTextSelectionNavigationDirection(4);

    /// `AppKit.NSTextSelectionNavigation.Direction.down`.
    pub const DOWN: NsTextSelectionNavigationDirection = NsTextSelectionNavigationDirection(5);
}

/// `AppKit.NSTextSelectionNavigation.LayoutOrientation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTextSelectionNavigation.LayoutOrientation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextSelectionNavigationLayoutOrientation(pub isize);

impl NsTextSelectionNavigationLayoutOrientation {
    /// `AppKit.NSTextSelectionNavigation.LayoutOrientation.horizontal`.
    pub const HORIZONTAL: NsTextSelectionNavigationLayoutOrientation =
        NsTextSelectionNavigationLayoutOrientation(0);

    /// `AppKit.NSTextSelectionNavigation.LayoutOrientation.vertical`.
    pub const VERTICAL: NsTextSelectionNavigationLayoutOrientation =
        NsTextSelectionNavigationLayoutOrientation(1);
}

/// `AppKit.NSTextSelectionNavigation.Modifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTextSelectionNavigation.Modifier", options)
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
    /// `AppKit.NSTextSelectionNavigation.Modifier.extend`.
    pub const EXTEND: NsTextSelectionNavigationModifier = NsTextSelectionNavigationModifier(1);

    /// `AppKit.NSTextSelectionNavigation.Modifier.visual`.
    pub const VISUAL: NsTextSelectionNavigationModifier = NsTextSelectionNavigationModifier(2);

    /// `AppKit.NSTextSelectionNavigation.Modifier.multiple`.
    pub const MULTIPLE: NsTextSelectionNavigationModifier = NsTextSelectionNavigationModifier(4);
}

/// `AppKit.NSTextSelectionNavigation.WritingDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTextSelectionNavigation.WritingDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextSelectionNavigationWritingDirection(pub isize);

impl NsTextSelectionNavigationWritingDirection {
    /// `AppKit.NSTextSelectionNavigation.WritingDirection.leftToRight`.
    pub const LEFT_TO_RIGHT: NsTextSelectionNavigationWritingDirection =
        NsTextSelectionNavigationWritingDirection(0);

    /// `AppKit.NSTextSelectionNavigation.WritingDirection.rightToLeft`.
    pub const RIGHT_TO_LEFT: NsTextSelectionNavigationWritingDirection =
        NsTextSelectionNavigationWritingDirection(1);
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
    /// `AppKit.NSTextStorage.attributeRuns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributeRuns"))]
    pub fn attribute_runs(&self) -> Vec<NsTextStorage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextStorage.attributeRuns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributeRuns", set))]
    pub fn set_attribute_runs(&self, value: &[&NsTextStorage]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.paragraphs`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paragraphs"))]
    pub fn paragraphs(&self) -> Vec<NsTextStorage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextStorage.paragraphs`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paragraphs", set))]
    pub fn set_paragraphs(&self, value: &[&NsTextStorage]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.words`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "words"))]
    pub fn words(&self) -> Vec<NsTextStorage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextStorage.words`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "words", set))]
    pub fn set_words(&self, value: &[&NsTextStorage]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.characters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "characters"))]
    pub fn characters(&self) -> Vec<NsTextStorage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextStorage.characters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "characters", set))]
    pub fn set_characters(&self, value: &[&NsTextStorage]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextStorage.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font"))]
    pub fn font(&self) -> Option<NsFont> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextStorage.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font", set))]
    pub fn set_font(&self, value: Option<&NsFont>) {
        let _ = value;
        match self.absent {}
    }
}
