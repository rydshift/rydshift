// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiAccessibilityCustomAction {
    /// `UIKit.UIAccessibilityCustomAction.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// Sets `UIKit.UIAccessibilityCustomAction.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name", set))]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAccessibilityCustomAction.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIAccessibilityCustomAction.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAccessibilityCustomAction.attributedName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedName"))]
    pub fn attributed_name(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// Sets `UIKit.UIAccessibilityCustomAction.attributedName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedName", set))]
    pub fn set_attributed_name(&self, value: &NsAttributedString) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAccessibilityCustomAction.category`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "category"))]
    pub fn category(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIAccessibilityCustomAction.category`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "category", set))]
    pub fn set_category(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAccessibilityCustomAction.editCategory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "editCategory"))]
    pub fn edit_category(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UIAccessibilityCustomAction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiAccessibilityCustomAction {
        main.never()
    }
}

/// `UIKit.UIAccessibilityCustomRotor`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIAccessibilityCustomRotor", main_actor)
)]
pub struct UiAccessibilityCustomRotor {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiAccessibilityCustomRotor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiAccessibilityCustomRotor {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIAccessibilityCustomRotor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiAccessibilityCustomRotor> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiAccessibilityCustomRotor) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiAccessibilityCustomRotor {
    /// `UIKit.UIAccessibilityCustomRotor.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// Sets `UIKit.UIAccessibilityCustomRotor.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name", set))]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAccessibilityCustomRotor.attributedName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedName"))]
    pub fn attributed_name(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// Sets `UIKit.UIAccessibilityCustomRotor.attributedName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedName", set))]
    pub fn set_attributed_name(&self, value: &NsAttributedString) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAccessibilityCustomRotor.systemRotorType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "systemRotorType"))]
    pub fn system_rotor_type(&self) -> UiAccessibilityCustomRotorSystemRotorType {
        match self.absent {}
    }

    /// `UIKit.UIAccessibilityCustomRotor.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiAccessibilityCustomRotor {
        main.never()
    }
}

/// `UIKit.UIAccessibilityCustomRotor.Direction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIAccessibilityCustomRotor.Direction")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiAccessibilityCustomRotorDirection(pub isize);

impl UiAccessibilityCustomRotorDirection {
    /// `UIKit.UIAccessibilityCustomRotor.Direction.previous`.
    pub const PREVIOUS: UiAccessibilityCustomRotorDirection =
        UiAccessibilityCustomRotorDirection(0);

    /// `UIKit.UIAccessibilityCustomRotor.Direction.next`.
    pub const NEXT: UiAccessibilityCustomRotorDirection = UiAccessibilityCustomRotorDirection(1);
}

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
