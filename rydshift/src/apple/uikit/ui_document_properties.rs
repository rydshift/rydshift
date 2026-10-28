// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIDocumentProperties`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDocumentProperties", main_actor)
)]
pub struct UiDocumentProperties {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDocumentProperties {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDocumentProperties {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDocumentProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDocumentProperties> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDocumentProperties) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiDocumentProperties {
    /// `UIKit.UIDocumentProperties.init(url:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(url:)"))]
    pub fn with_url(main: MainThread, url: &Url) -> UiDocumentProperties {
        let _ = url;
        main.never()
    }

    /// `UIKit.UIDocumentProperties.wantsIconRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wantsIconRepresentation"))]
    pub fn wants_icon_representation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentProperties.wantsIconRepresentation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "wantsIconRepresentation", set)
    )]
    pub fn set_wants_icon_representation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UIDocument.SaveOperation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIDocument.SaveOperation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiDocumentSaveOperation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "forCreating"))]
    ForCreating,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "forOverwriting"))]
    ForOverwriting,
}

/// `UIKit.UIDocument.State`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIDocument.State"))]
pub struct UiDocumentState {
    pub(crate) absent: Absent,
}

impl Clone for UiDocumentState {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiDocumentState {
    /// `UIKit.UIDocument.State.normal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "normal"))]
    pub fn normal(platform: Platform) -> UiDocumentState {
        platform.never()
    }

    /// `UIKit.UIDocument.State.closed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "closed"))]
    pub fn closed(platform: Platform) -> UiDocumentState {
        platform.never()
    }

    /// `UIKit.UIDocument.State.inConflict`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inConflict"))]
    pub fn in_conflict(platform: Platform) -> UiDocumentState {
        platform.never()
    }

    /// `UIKit.UIDocument.State.savingError`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "savingError"))]
    pub fn saving_error(platform: Platform) -> UiDocumentState {
        platform.never()
    }

    /// `UIKit.UIDocument.State.editingDisabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "editingDisabled"))]
    pub fn editing_disabled(platform: Platform) -> UiDocumentState {
        platform.never()
    }

    /// `UIKit.UIDocument.State.progressAvailable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "progressAvailable"))]
    pub fn progress_available(platform: Platform) -> UiDocumentState {
        platform.never()
    }
}

/// `UIKit.UIDocumentViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDocumentViewController", main_actor)
)]
pub struct UiDocumentViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDocumentViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDocumentViewController {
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

    /// The value, where `object` is a `UIKit.UIDocumentViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDocumentViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDocumentViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}
