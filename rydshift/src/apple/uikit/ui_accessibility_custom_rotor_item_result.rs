// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIAccessibilityCustomRotorItemResult`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIAccessibilityCustomRotorItemResult", main_actor)
)]
pub struct UiAccessibilityCustomRotorItemResult {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiAccessibilityCustomRotorItemResult {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiAccessibilityCustomRotorItemResult {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIAccessibilityCustomRotorItemResult`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiAccessibilityCustomRotorItemResult> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiAccessibilityCustomRotorItemResult) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiAccessibilityCustomRotorItemResult {
    /// `UIKit.UIAccessibilityCustomRotorItemResult.targetRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "targetRange"))]
    pub fn target_range(&self) -> Option<UiTextRange> {
        match self.absent {}
    }

    /// Sets `UIKit.UIAccessibilityCustomRotorItemResult.targetRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "targetRange", set))]
    pub fn set_target_range(&self, value: Option<&UiTextRange>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAccessibilityCustomRotorItemResult.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiAccessibilityCustomRotorItemResult {
        main.never()
    }
}

/// `UIKit.UIAccessibilityCustomRotorSearchPredicate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIAccessibilityCustomRotorSearchPredicate", main_actor)
)]
pub struct UiAccessibilityCustomRotorSearchPredicate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiAccessibilityCustomRotorSearchPredicate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiAccessibilityCustomRotorSearchPredicate {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIAccessibilityCustomRotorSearchPredicate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiAccessibilityCustomRotorSearchPredicate> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiAccessibilityCustomRotorSearchPredicate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiAccessibilityCustomRotorSearchPredicate {
    /// `UIKit.UIAccessibilityCustomRotorSearchPredicate.currentItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentItem"))]
    pub fn current_item(&self) -> UiAccessibilityCustomRotorItemResult {
        match self.absent {}
    }

    /// Sets `UIKit.UIAccessibilityCustomRotorSearchPredicate.currentItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentItem", set))]
    pub fn set_current_item(&self, value: &UiAccessibilityCustomRotorItemResult) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAccessibilityCustomRotorSearchPredicate.searchDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchDirection"))]
    pub fn search_direction(&self) -> UiAccessibilityCustomRotorDirection {
        match self.absent {}
    }

    /// Sets `UIKit.UIAccessibilityCustomRotorSearchPredicate.searchDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchDirection", set))]
    pub fn set_search_direction(&self, value: UiAccessibilityCustomRotorDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAccessibilityCustomRotorSearchPredicate.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiAccessibilityCustomRotorSearchPredicate {
        main.never()
    }
}

/// `UIKit.UIAccessibilityCustomRotor.SystemRotorType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIAccessibilityCustomRotor.SystemRotorType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiAccessibilityCustomRotorSystemRotorType(pub isize);
