// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiAccessibilityZoomType {
    /// `UIKit.UIAccessibility.ZoomType.insertionPoint`.
    pub const INSERTION_POINT: UiAccessibilityZoomType = UiAccessibilityZoomType(0);
}

/// `UIKit.UIAction`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIAction", main_actor))]
pub struct UiAction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiAction {
    /// The value as a `UIKit.UIMenuElement`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_menu_element(&self) -> UiMenuElement {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiAction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiAction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiAction {
    /// `UIKit.UIAction.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// Sets `UIKit.UIAction.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAction.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIAction.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAction.discoverabilityTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "discoverabilityTitle"))]
    pub fn discoverability_title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIAction.discoverabilityTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "discoverabilityTitle", set))]
    pub fn set_discoverability_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAction.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> UiActionIdentifier {
        match self.absent {}
    }

    /// `UIKit.UIAction.attributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributes"))]
    pub fn attributes(&self) -> UiMenuElementAttributes {
        match self.absent {}
    }

    /// Sets `UIKit.UIAction.attributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributes", set))]
    pub fn set_attributes(&self, value: UiMenuElementAttributes) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAction.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state"))]
    pub fn state(&self) -> UiMenuElementState {
        match self.absent {}
    }
}

impl UiAction {
    /// Sets `UIKit.UIAction.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state", set))]
    pub fn set_state(&self, value: UiMenuElementState) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAction.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiAction> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIAction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiAction {
        main.never()
    }

    /// `UIKit.UIAction.selectedImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedImage"))]
    pub fn selected_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIAction.selectedImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedImage", set))]
    pub fn set_selected_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAction.presentationSourceItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentationSourceItem"))]
    pub fn presentation_source_item(&self) -> Option<AnyUiPopoverPresentationControllerSourceItem> {
        match self.absent {}
    }

    /// `UIKit.UIAction.performWithSender(_:target:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "performWithSender(_:target:)")
    )]
    pub fn perform_with_sender(&self, sender: Option<&NsObject>, target: Option<&NsObject>) {
        let _ = (sender, target);
        match self.absent {}
    }
}

/// `UIKit.UIAction.Identifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIAction.Identifier")
)]
pub struct UiActionIdentifier {
    pub(crate) absent: Absent,
}

impl Clone for UiActionIdentifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
