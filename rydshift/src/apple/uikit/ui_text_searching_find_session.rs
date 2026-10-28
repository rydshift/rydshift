// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITextSearchingFindSession`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextSearchingFindSession", main_actor)
)]
pub struct UiTextSearchingFindSession {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextSearchingFindSession {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextSearchingFindSession {
    /// The value as a `UIKit.UIFindSession`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_find_session(&self) -> UiFindSession {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextSearchingFindSession`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextSearchingFindSession> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextSearchingFindSession) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UITextSelectionDisplayInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextSelectionDisplayInteraction", main_actor)
)]
pub struct UiTextSelectionDisplayInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextSelectionDisplayInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextSelectionDisplayInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextSelectionDisplayInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextSelectionDisplayInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextSelectionDisplayInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTextSelectionDisplayInteraction {
    /// `UIKit.UITextSelectionDisplayInteraction.isActivated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isActivated"))]
    pub fn is_activated(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITextSelectionDisplayInteraction.isActivated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isActivated", set))]
    pub fn set_is_activated(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextSelectionDisplayInteraction.layoutManagedSubviews()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "layoutManagedSubviews()"))]
    pub fn layout_managed_subviews(&self) {
        match self.absent {}
    }

    /// `UIKit.UITextSelectionDisplayInteraction.setNeedsSelectionUpdate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setNeedsSelectionUpdate()"))]
    pub fn set_needs_selection_update(&self) {
        match self.absent {}
    }

    /// `UIKit.UITextSelectionDisplayInteraction.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UITextSelectionDisplayInteraction.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UITextSelectionDisplayInteraction.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}

/// `UIKit.UITextSelectionRect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextSelectionRect", main_actor)
)]
pub struct UiTextSelectionRect {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextSelectionRect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextSelectionRect {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextSelectionRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextSelectionRect> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextSelectionRect) -> bool {
        let _ = other;
        match self.absent {}
    }
}
