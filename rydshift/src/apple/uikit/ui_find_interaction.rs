// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIFindInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIFindInteraction", main_actor)
)]
pub struct UiFindInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiFindInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiFindInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFindInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFindInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFindInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiFindInteraction {
    /// `UIKit.UIFindInteraction.isFindNavigatorVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFindNavigatorVisible"))]
    pub fn is_find_navigator_visible(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIFindInteraction.activeFindSession`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "activeFindSession"))]
    pub fn active_find_session(&self) -> Option<UiFindSession> {
        match self.absent {}
    }

    /// `UIKit.UIFindInteraction.searchText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchText"))]
    pub fn search_text(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIFindInteraction.searchText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchText", set))]
    pub fn set_search_text(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFindInteraction.replacementText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "replacementText"))]
    pub fn replacement_text(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIFindInteraction.replacementText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "replacementText", set))]
    pub fn set_replacement_text(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFindInteraction.presentFindNavigator(showingReplace:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentFindNavigator(showingReplace:)")
    )]
    pub fn present_find_navigator(&self, showing_replace: bool) {
        let _ = showing_replace;
        match self.absent {}
    }

    /// `UIKit.UIFindInteraction.dismissFindNavigator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dismissFindNavigator()"))]
    pub fn dismiss_find_navigator(&self) {
        match self.absent {}
    }

    /// `UIKit.UIFindInteraction.findNext()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "findNext()"))]
    pub fn find_next(&self) {
        match self.absent {}
    }

    /// `UIKit.UIFindInteraction.findPrevious()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "findPrevious()"))]
    pub fn find_previous(&self) {
        match self.absent {}
    }
}

impl UiFindInteraction {
    /// `UIKit.UIFindInteraction.updateResultCount()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateResultCount()"))]
    pub fn update_result_count(&self) {
        match self.absent {}
    }

    /// `UIKit.UIFindInteraction.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIFindInteraction.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIFindInteraction.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}

/// `UIKit.UIFindSession`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIFindSession", main_actor)
)]
pub struct UiFindSession {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiFindSession {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiFindSession {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFindSession`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFindSession> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFindSession) -> bool {
        let _ = other;
        match self.absent {}
    }
}
