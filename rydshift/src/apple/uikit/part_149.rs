// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiDocumentViewControllerLaunchOptions {
    /// `UIKit.UIDocumentViewController.LaunchOptions.documentTargetView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentTargetView"))]
    pub fn document_target_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentViewController.LaunchOptions.documentTargetView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentTargetView", set))]
    pub fn set_document_target_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentViewController.LaunchOptions.foregroundAccessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "foregroundAccessoryView"))]
    pub fn foreground_accessory_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentViewController.LaunchOptions.foregroundAccessoryView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "foregroundAccessoryView", set)
    )]
    pub fn set_foreground_accessory_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentViewController.LaunchOptions.backgroundAccessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundAccessoryView"))]
    pub fn background_accessory_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentViewController.LaunchOptions.backgroundAccessoryView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundAccessoryView", set)
    )]
    pub fn set_background_accessory_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentViewController.LaunchOptions.createDocumentAction(withIntent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "createDocumentAction(withIntent:)")
    )]
    pub fn create_document_action(main: MainThread, intent: &UiDocumentCreationIntent) -> UiAction {
        let _ = intent;
        main.never()
    }

    /// `UIKit.UIDocumentViewController.LaunchOptions.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiDocumentViewControllerLaunchOptions {
        main.never()
    }
}

/// `UIKit.UIDragInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDragInteraction", main_actor)
)]
pub struct UiDragInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDragInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDragInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDragInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDragInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDragInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiDragInteraction {
    /// `UIKit.UIDragInteraction.allowsSimultaneousRecognitionDuringLift`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsSimultaneousRecognitionDuringLift")
    )]
    pub fn allows_simultaneous_recognition_during_lift(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIDragInteraction.allowsSimultaneousRecognitionDuringLift`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsSimultaneousRecognitionDuringLift", set)
    )]
    pub fn set_allows_simultaneous_recognition_during_lift(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDragInteraction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIDragInteraction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDragInteraction.isEnabledByDefault`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isEnabledByDefault"))]
    pub fn is_enabled_by_default(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIDragInteraction.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIDragInteraction.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIDragInteraction.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}

/// `UIKit.UIDragItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIDragItem", main_actor))]
pub struct UiDragItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDragItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDragItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDragItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDragItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDragItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiDragItem {
    /// `UIKit.UIDragItem.init(itemProvider:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(itemProvider:)"))]
    pub fn with_item_provider(main: MainThread, item_provider: &NsItemProvider) -> UiDragItem {
        let _ = item_provider;
        main.never()
    }

    /// `UIKit.UIDragItem.itemProvider`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemProvider"))]
    pub fn item_provider(&self) -> NsItemProvider {
        match self.absent {}
    }

    /// `UIKit.UIDragItem.setNeedsDropPreviewUpdate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setNeedsDropPreviewUpdate()"))]
    pub fn set_needs_drop_preview_update(&self) {
        match self.absent {}
    }
}
