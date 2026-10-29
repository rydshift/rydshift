// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UICommand`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UICommand", main_actor))]
pub struct UiCommand {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCommand {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCommand {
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

    /// The value, where `object` is a `UIKit.UICommand`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCommand> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCommand) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCommand {
    /// `UIKit.UICommand.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// Sets `UIKit.UICommand.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICommand.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UICommand.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICommand.discoverabilityTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "discoverabilityTitle"))]
    pub fn discoverability_title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UICommand.discoverabilityTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "discoverabilityTitle", set))]
    pub fn set_discoverability_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICommand.attributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributes"))]
    pub fn attributes(&self) -> UiMenuElementAttributes {
        match self.absent {}
    }

    /// Sets `UIKit.UICommand.attributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributes", set))]
    pub fn set_attributes(&self, value: UiMenuElementAttributes) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICommand.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state"))]
    pub fn state(&self) -> UiMenuElementState {
        match self.absent {}
    }

    /// Sets `UIKit.UICommand.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state", set))]
    pub fn set_state(&self, value: UiMenuElementState) {
        let _ = value;
        match self.absent {}
    }
}

impl UiCommand {
    /// `UIKit.UICommand.alternates`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternates"))]
    pub fn alternates(&self) -> Vec<UiCommandAlternate> {
        match self.absent {}
    }

    /// `UIKit.UICommand.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiCommand> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UICommand.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCommand {
        main.never()
    }

    /// `UIKit.UICommand.selectedImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedImage"))]
    pub fn selected_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UICommand.selectedImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedImage", set))]
    pub fn set_selected_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICommand.presentationSourceItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentationSourceItem"))]
    pub fn presentation_source_item(&self) -> Option<AnyUiPopoverPresentationControllerSourceItem> {
        match self.absent {}
    }

    /// `UIKit.UICommand.performWithSender(_:target:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "performWithSender(_:target:)")
    )]
    pub fn perform_with_sender(&self, sender: Option<&NsObject>, target: Option<&NsObject>) {
        let _ = (sender, target);
        match self.absent {}
    }
}

/// `UIKit.UICommandAlternate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICommandAlternate", main_actor)
)]
pub struct UiCommandAlternate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCommandAlternate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCommandAlternate {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICommandAlternate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCommandAlternate> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCommandAlternate) -> bool {
        let _ = other;
        match self.absent {}
    }
}
