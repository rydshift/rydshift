// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiLongPressGestureRecognizer {
    /// `UIKit.UILongPressGestureRecognizer.numberOfTapsRequired`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfTapsRequired"))]
    pub fn number_of_taps_required(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UILongPressGestureRecognizer.numberOfTapsRequired`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfTapsRequired", set))]
    pub fn set_number_of_taps_required(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILongPressGestureRecognizer.numberOfTouchesRequired`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfTouchesRequired"))]
    pub fn number_of_touches_required(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UILongPressGestureRecognizer.numberOfTouchesRequired`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "numberOfTouchesRequired", set)
    )]
    pub fn set_number_of_touches_required(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILongPressGestureRecognizer.minimumPressDuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumPressDuration"))]
    pub fn minimum_press_duration(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UILongPressGestureRecognizer.minimumPressDuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumPressDuration", set))]
    pub fn set_minimum_press_duration(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILongPressGestureRecognizer.allowableMovement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowableMovement"))]
    pub fn allowable_movement(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UILongPressGestureRecognizer.allowableMovement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowableMovement", set))]
    pub fn set_allowable_movement(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILongPressGestureRecognizer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiLongPressGestureRecognizer {
        main.never()
    }

    /// `UIKit.UILongPressGestureRecognizer.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiLongPressGestureRecognizer> {
        let _ = coder;
        main.never()
    }
}

/// `any UIKit.UILookToDictateCapable`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UILookToDictateCapable")
)]
pub struct AnyUiLookToDictateCapable {
    pub(crate) absent: Absent,
}

impl Clone for AnyUiLookToDictateCapable {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUiLookToDictateCapable {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiLookToDictateCapable) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIManagedDocument`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIManagedDocument", main_actor)
)]
pub struct UiManagedDocument {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiManagedDocument {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiManagedDocument {
    /// The value as a `UIKit.UIDocument`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_document(&self) -> UiDocument {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIManagedDocument`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiManagedDocument> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiManagedDocument) -> bool {
        let _ = other;
        match self.absent {}
    }
}
