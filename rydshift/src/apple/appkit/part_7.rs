// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAccessibilityCustomRotor {
    /// `AppKit.NSAccessibilityCustomRotor.init(label:itemSearchDelegate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(label:itemSearchDelegate:)")
    )]
    pub fn with_label_item_search_delegate(
        platform: Platform,
        label: &str,
        item_search_delegate: &AnyNsAccessibilityCustomRotorItemSearchDelegate,
    ) -> NsAccessibilityCustomRotor {
        let _ = (label, item_search_delegate);
        platform.never()
    }

    /// `AppKit.NSAccessibilityCustomRotor.init(rotorType:itemSearchDelegate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rotorType:itemSearchDelegate:)")
    )]
    pub fn with_rotor_type_item_search_delegate(
        platform: Platform,
        rotor_type: NsAccessibilityCustomRotorRotorType,
        item_search_delegate: &AnyNsAccessibilityCustomRotorItemSearchDelegate,
    ) -> NsAccessibilityCustomRotor {
        let _ = (rotor_type, item_search_delegate);
        platform.never()
    }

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

    /// `AppKit.NSAccessibilityCustomRotor.itemSearchDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemSearchDelegate"))]
    pub fn item_search_delegate(&self) -> Option<AnyNsAccessibilityCustomRotorItemSearchDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSAccessibilityCustomRotor.itemSearchDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemSearchDelegate", set))]
    pub fn set_item_search_delegate(
        &self,
        value: Option<&AnyNsAccessibilityCustomRotorItemSearchDelegate>,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityCustomRotor.itemLoadingDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemLoadingDelegate"))]
    pub fn item_loading_delegate(&self) -> Option<AnyNsAccessibilityElementLoading> {
        match self.absent {}
    }

    /// Sets `AppKit.NSAccessibilityCustomRotor.itemLoadingDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemLoadingDelegate", set))]
    pub fn set_item_loading_delegate(&self, value: Option<&AnyNsAccessibilityElementLoading>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsAccessibilityCustomRotor {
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
    /// `AppKit.NSAccessibilityCustomRotor.ItemResult.init(targetElement:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(targetElement:)"))]
    pub fn with_target_element(
        platform: Platform,
        target_element: &AnyNsAccessibilityElementProtocol,
    ) -> NsAccessibilityCustomRotorItemResult {
        let _ = target_element;
        platform.never()
    }

    /// `AppKit.NSAccessibilityCustomRotor.ItemResult.targetElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "targetElement"))]
    pub fn target_element(&self) -> Option<AnyNsAccessibilityElementProtocol> {
        match self.absent {}
    }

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

/// `any AppKit.NSAccessibilityCustomRotorItemSearchDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSAccessibilityCustomRotorItemSearchDelegate")
)]
pub struct AnyNsAccessibilityCustomRotorItemSearchDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsAccessibilityCustomRotorItemSearchDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsAccessibilityCustomRotorItemSearchDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsAccessibilityCustomRotorItemSearchDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSAccessibilityCustomRotor.RotorType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSAccessibilityCustomRotor.RotorType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsAccessibilityCustomRotorRotorType(pub isize);
