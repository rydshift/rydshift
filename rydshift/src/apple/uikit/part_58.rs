// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiActionIdentifier {
    /// `UIKit.UIAction.Identifier.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", main_actor))]
    pub fn new(main: MainThread, raw_value: &str) -> UiActionIdentifier {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UIAction.Identifier.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> UiActionIdentifier {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UIAction.Identifier.paste`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "paste", main_actor))]
    pub fn paste(main: MainThread) -> UiActionIdentifier {
        main.never()
    }

    /// `UIKit.UIAction.Identifier.pasteAndMatchStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "pasteAndMatchStyle", main_actor)
    )]
    pub fn paste_and_match_style(main: MainThread) -> UiActionIdentifier {
        main.never()
    }

    /// `UIKit.UIAction.Identifier.pasteAndGo`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "pasteAndGo", main_actor)
    )]
    pub fn paste_and_go(main: MainThread) -> UiActionIdentifier {
        main.never()
    }

    /// `UIKit.UIAction.Identifier.pasteAndSearch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "pasteAndSearch", main_actor)
    )]
    pub fn paste_and_search(main: MainThread) -> UiActionIdentifier {
        main.never()
    }

    /// `UIKit.UIAction.Identifier.newFromPasteboard`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "newFromPasteboard",
            main_actor,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn new_from_pasteboard(
        main: MainThread,
        since: SinceIos26_0Catalyst26_0,
    ) -> UiActionIdentifier {
        let _ = since;
        main.never()
    }
}

/// `any UIKit.UIActionSheetDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIActionSheetDelegate", main_actor)
)]
pub struct AnyUiActionSheetDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiActionSheetDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiActionSheetDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiActionSheetDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}
