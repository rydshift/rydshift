// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIDocumentInteractionController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDocumentInteractionController", main_actor)
)]
pub struct UiDocumentInteractionController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDocumentInteractionController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDocumentInteractionController {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDocumentInteractionController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDocumentInteractionController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDocumentInteractionController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiDocumentInteractionController {
    /// `UIKit.UIDocumentInteractionController.init(url:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(url:)"))]
    pub fn with_url(main: MainThread, url: &Url) -> UiDocumentInteractionController {
        let _ = url;
        main.never()
    }

    /// `UIKit.UIDocumentInteractionController.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentInteractionController.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url", set))]
    pub fn set_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentInteractionController.uti`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "uti"))]
    pub fn uti(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentInteractionController.uti`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "uti", set))]
    pub fn set_uti(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentInteractionController.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentInteractionController.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name", set))]
    pub fn set_name(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentInteractionController.icons`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "icons"))]
    pub fn icons(&self) -> Vec<UiImage> {
        match self.absent {}
    }

    /// `UIKit.UIDocumentInteractionController.presentOptionsMenu(from:in:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentOptionsMenu(from:in:animated:)")
    )]
    pub fn present_options_menu_from_in_animated(
        &self,
        rect: CgRect,
        view: &UiView,
        animated: bool,
    ) -> bool {
        let _ = (rect, view, animated);
        match self.absent {}
    }

    /// `UIKit.UIDocumentInteractionController.presentOptionsMenu(from:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentOptionsMenu(from:animated:)")
    )]
    pub fn present_options_menu_from_animated(
        &self,
        item: &UiBarButtonItem,
        animated: bool,
    ) -> bool {
        let _ = (item, animated);
        match self.absent {}
    }
}

impl UiDocumentInteractionController {
    /// `UIKit.UIDocumentInteractionController.presentPreview(animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "presentPreview(animated:)"))]
    pub fn present_preview(&self, animated: bool) -> bool {
        let _ = animated;
        match self.absent {}
    }

    /// `UIKit.UIDocumentInteractionController.presentOpenInMenu(from:in:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentOpenInMenu(from:in:animated:)")
    )]
    pub fn present_open_in_menu_from_in_animated(
        &self,
        rect: CgRect,
        view: &UiView,
        animated: bool,
    ) -> bool {
        let _ = (rect, view, animated);
        match self.absent {}
    }

    /// `UIKit.UIDocumentInteractionController.presentOpenInMenu(from:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentOpenInMenu(from:animated:)")
    )]
    pub fn present_open_in_menu_from_animated(
        &self,
        item: &UiBarButtonItem,
        animated: bool,
    ) -> bool {
        let _ = (item, animated);
        match self.absent {}
    }

    /// `UIKit.UIDocumentInteractionController.dismissPreview(animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dismissPreview(animated:)"))]
    pub fn dismiss_preview(&self, animated: bool) {
        let _ = animated;
        match self.absent {}
    }

    /// `UIKit.UIDocumentInteractionController.dismissMenu(animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dismissMenu(animated:)"))]
    pub fn dismiss_menu(&self, animated: bool) {
        let _ = animated;
        match self.absent {}
    }

    /// `UIKit.UIDocumentInteractionController.gestureRecognizers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "gestureRecognizers"))]
    pub fn gesture_recognizers(&self) -> Vec<UiGestureRecognizer> {
        match self.absent {}
    }

    /// `UIKit.UIDocumentInteractionController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiDocumentInteractionController {
        main.never()
    }
}
