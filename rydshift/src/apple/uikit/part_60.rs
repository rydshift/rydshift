// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiAlertAction {
    /// `UIKit.UIAlertAction.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIAlertAction.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> UiAlertActionStyle {
        match self.absent {}
    }

    /// `UIKit.UIAlertAction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIAlertAction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAlertAction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiAlertAction {
        main.never()
    }

    /// `UIKit.UIAlertAction.accessibilityIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityIdentifier"))]
    pub fn accessibility_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIAlertAction.accessibilityIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityIdentifier", set)
    )]
    pub fn set_accessibility_identifier(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UIAlertAction.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIAlertAction.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiAlertActionStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cancel"))]
    Cancel,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "destructive"))]
    Destructive,
}

/// `UIKit.UIAlertController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIAlertController", main_actor)
)]
pub struct UiAlertController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiAlertController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiAlertController {
    /// The value as a `UIKit.UIViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view_controller(&self) -> UiViewController {
        match self.absent {}
    }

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

    /// The value, where `object` is a `UIKit.UIAlertController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiAlertController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiAlertController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiAlertController {
    /// `UIKit.UIAlertController.init(title:message:preferredStyle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(title:message:preferredStyle:)")
    )]
    pub fn with_title_message_preferred_style(
        main: MainThread,
        title: Option<&str>,
        message: Option<&str>,
        preferred_style: UiAlertControllerStyle,
    ) -> UiAlertController {
        let _ = (title, message, preferred_style);
        main.never()
    }

    /// `UIKit.UIAlertController.addAction(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addAction(_:)"))]
    pub fn add_action(&self, action: &UiAlertAction) {
        let _ = action;
        match self.absent {}
    }

    /// `UIKit.UIAlertController.actions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "actions"))]
    pub fn actions(&self) -> Vec<UiAlertAction> {
        match self.absent {}
    }

    /// `UIKit.UIAlertController.preferredAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredAction"))]
    pub fn preferred_action(&self) -> Option<UiAlertAction> {
        match self.absent {}
    }

    /// Sets `UIKit.UIAlertController.preferredAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredAction", set))]
    pub fn set_preferred_action(&self, value: Option<&UiAlertAction>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAlertController.textFields`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textFields"))]
    pub fn text_fields(&self) -> Option<Vec<UiTextField>> {
        match self.absent {}
    }

    /// `UIKit.UIAlertController.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIAlertController.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAlertController.message`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "message"))]
    pub fn message(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIAlertController.message`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "message", set))]
    pub fn set_message(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}
