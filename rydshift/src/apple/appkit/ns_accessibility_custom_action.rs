// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSAccessibilityCustomAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSAccessibilityCustomAction")
)]
pub struct NsAccessibilityCustomAction {
    pub(crate) absent: Absent,
}

impl Clone for NsAccessibilityCustomAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAccessibilityCustomAction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSAccessibilityCustomAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsAccessibilityCustomAction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsAccessibilityCustomAction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsAccessibilityCustomAction {
    /// `AppKit.NSAccessibilityCustomAction.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSAccessibilityCustomAction.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name", set))]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityCustomAction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsAccessibilityCustomAction {
        platform.never()
    }
}

/// `AppKit.NSAccessibilityCustomRotor`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSAccessibilityCustomRotor")
)]
pub struct NsAccessibilityCustomRotor {
    pub(crate) absent: Absent,
}

impl Clone for NsAccessibilityCustomRotor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAccessibilityCustomRotor {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSAccessibilityCustomRotor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsAccessibilityCustomRotor> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsAccessibilityCustomRotor) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsAccessibilityCustomRotor {
    /// `AppKit.NSAccessibilityCustomRotor.type`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "type"))]
    pub fn type_(&self) -> NsAccessibilityCustomRotorRotorType {
        match self.absent {}
    }

    /// Sets `AppKit.NSAccessibilityCustomRotor.type`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "type", set))]
    pub fn set_type(&self, value: NsAccessibilityCustomRotorRotorType) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityCustomRotor.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSAccessibilityCustomRotor.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label", set))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityCustomRotor.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsAccessibilityCustomRotor {
        platform.never()
    }
}

/// `AppKit.NSAccessibilityCustomRotor.ItemResult`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSAccessibilityCustomRotor.ItemResult")
)]
pub struct NsAccessibilityCustomRotorItemResult {
    pub(crate) absent: Absent,
}

impl Clone for NsAccessibilityCustomRotorItemResult {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAccessibilityCustomRotorItemResult {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSAccessibilityCustomRotor.ItemResult`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsAccessibilityCustomRotorItemResult> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsAccessibilityCustomRotorItemResult) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsAccessibilityCustomRotorItemResult {
    /// `AppKit.NSAccessibilityCustomRotor.ItemResult.targetRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "targetRange"))]
    pub fn target_range(&self) -> NsRange {
        match self.absent {}
    }

    /// Sets `AppKit.NSAccessibilityCustomRotor.ItemResult.targetRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "targetRange", set))]
    pub fn set_target_range(&self, value: NsRange) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityCustomRotor.ItemResult.customLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customLabel"))]
    pub fn custom_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSAccessibilityCustomRotor.ItemResult.customLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customLabel", set))]
    pub fn set_custom_label(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}
