// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiAccessibilityCustomRotorSystemRotorType {
    /// `UIKit.UIAccessibilityCustomRotor.SystemRotorType.none`.
    pub const NONE: UiAccessibilityCustomRotorSystemRotorType =
        UiAccessibilityCustomRotorSystemRotorType(0);

    /// `UIKit.UIAccessibilityCustomRotor.SystemRotorType.link`.
    pub const LINK: UiAccessibilityCustomRotorSystemRotorType =
        UiAccessibilityCustomRotorSystemRotorType(1);

    /// `UIKit.UIAccessibilityCustomRotor.SystemRotorType.visitedLink`.
    pub const VISITED_LINK: UiAccessibilityCustomRotorSystemRotorType =
        UiAccessibilityCustomRotorSystemRotorType(2);

    /// `UIKit.UIAccessibilityCustomRotor.SystemRotorType.heading`.
    pub const HEADING: UiAccessibilityCustomRotorSystemRotorType =
        UiAccessibilityCustomRotorSystemRotorType(3);

    /// `UIKit.UIAccessibilityCustomRotor.SystemRotorType.headingLevel1`.
    pub const HEADING_LEVEL_1: UiAccessibilityCustomRotorSystemRotorType =
        UiAccessibilityCustomRotorSystemRotorType(4);

    /// `UIKit.UIAccessibilityCustomRotor.SystemRotorType.headingLevel2`.
    pub const HEADING_LEVEL_2: UiAccessibilityCustomRotorSystemRotorType =
        UiAccessibilityCustomRotorSystemRotorType(5);

    /// `UIKit.UIAccessibilityCustomRotor.SystemRotorType.headingLevel3`.
    pub const HEADING_LEVEL_3: UiAccessibilityCustomRotorSystemRotorType =
        UiAccessibilityCustomRotorSystemRotorType(6);

    /// `UIKit.UIAccessibilityCustomRotor.SystemRotorType.headingLevel4`.
    pub const HEADING_LEVEL_4: UiAccessibilityCustomRotorSystemRotorType =
        UiAccessibilityCustomRotorSystemRotorType(7);

    /// `UIKit.UIAccessibilityCustomRotor.SystemRotorType.headingLevel5`.
    pub const HEADING_LEVEL_5: UiAccessibilityCustomRotorSystemRotorType =
        UiAccessibilityCustomRotorSystemRotorType(8);

    /// `UIKit.UIAccessibilityCustomRotor.SystemRotorType.headingLevel6`.
    pub const HEADING_LEVEL_6: UiAccessibilityCustomRotorSystemRotorType =
        UiAccessibilityCustomRotorSystemRotorType(9);

    /// `UIKit.UIAccessibilityCustomRotor.SystemRotorType.boldText`.
    pub const BOLD_TEXT: UiAccessibilityCustomRotorSystemRotorType =
        UiAccessibilityCustomRotorSystemRotorType(10);

    /// `UIKit.UIAccessibilityCustomRotor.SystemRotorType.italicText`.
    pub const ITALIC_TEXT: UiAccessibilityCustomRotorSystemRotorType =
        UiAccessibilityCustomRotorSystemRotorType(11);

    /// `UIKit.UIAccessibilityCustomRotor.SystemRotorType.underlineText`.
    pub const UNDERLINE_TEXT: UiAccessibilityCustomRotorSystemRotorType =
        UiAccessibilityCustomRotorSystemRotorType(12);

    /// `UIKit.UIAccessibilityCustomRotor.SystemRotorType.misspelledWord`.
    pub const MISSPELLED_WORD: UiAccessibilityCustomRotorSystemRotorType =
        UiAccessibilityCustomRotorSystemRotorType(13);

    /// `UIKit.UIAccessibilityCustomRotor.SystemRotorType.image`.
    pub const IMAGE: UiAccessibilityCustomRotorSystemRotorType =
        UiAccessibilityCustomRotorSystemRotorType(14);

    /// `UIKit.UIAccessibilityCustomRotor.SystemRotorType.textField`.
    pub const TEXT_FIELD: UiAccessibilityCustomRotorSystemRotorType =
        UiAccessibilityCustomRotorSystemRotorType(15);

    /// `UIKit.UIAccessibilityCustomRotor.SystemRotorType.table`.
    pub const TABLE: UiAccessibilityCustomRotorSystemRotorType =
        UiAccessibilityCustomRotorSystemRotorType(16);

    /// `UIKit.UIAccessibilityCustomRotor.SystemRotorType.list`.
    pub const LIST: UiAccessibilityCustomRotorSystemRotorType =
        UiAccessibilityCustomRotorSystemRotorType(17);

    /// `UIKit.UIAccessibilityCustomRotor.SystemRotorType.landmark`.
    pub const LANDMARK: UiAccessibilityCustomRotorSystemRotorType =
        UiAccessibilityCustomRotorSystemRotorType(18);
}

/// `UIKit.UIAccessibility.DirectTouchOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIAccessibility.DirectTouchOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiAccessibilityDirectTouchOptions(pub usize);

impl std::ops::BitOr for UiAccessibilityDirectTouchOptions {
    type Output = UiAccessibilityDirectTouchOptions;

    fn bitor(self, other: UiAccessibilityDirectTouchOptions) -> UiAccessibilityDirectTouchOptions {
        UiAccessibilityDirectTouchOptions(self.0 | other.0)
    }
}

impl UiAccessibilityDirectTouchOptions {
    /// `UIKit.UIAccessibility.DirectTouchOptions.silentOnTouch`.
    pub const SILENT_ON_TOUCH: UiAccessibilityDirectTouchOptions =
        UiAccessibilityDirectTouchOptions(1);

    /// `UIKit.UIAccessibility.DirectTouchOptions.requiresActivation`.
    pub const REQUIRES_ACTIVATION: UiAccessibilityDirectTouchOptions =
        UiAccessibilityDirectTouchOptions(2);
}

/// `UIKit.UIAccessibilityElement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIAccessibilityElement", main_actor)
)]
pub struct UiAccessibilityElement {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiAccessibilityElement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiAccessibilityElement {
    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIAccessibilityElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiAccessibilityElement> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiAccessibilityElement) -> bool {
        let _ = other;
        match self.absent {}
    }
}
