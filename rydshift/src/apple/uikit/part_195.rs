// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `UIKit.UIFindInteraction.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiFindInteractionDelegate> {
        match self.absent {}
    }

    /// `UIKit.UIFindInteraction.init(sessionDelegate:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(sessionDelegate:)"))]
    pub fn with_session_delegate(
        main: MainThread,
        session_delegate: &AnyUiFindInteractionDelegate,
    ) -> UiFindInteraction {
        let _ = session_delegate;
        main.never()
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
}

impl UiFindInteraction {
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

    /// `UIKit.UIFindInteraction.updateResultCount()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateResultCount()"))]
    pub fn update_result_count(&self) {
        match self.absent {}
    }

    /// `UIKit.UIFindInteraction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiFindInteraction {
        main.never()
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

/// `any UIKit.UIFindInteractionDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIFindInteractionDelegate", main_actor)
)]
pub struct AnyUiFindInteractionDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiFindInteractionDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiFindInteractionDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiFindInteractionDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiFindInteractionDelegate {
    /// An object that conforms to `UIKit.UIFindInteractionDelegate` by `value`'s impl of `UiFindInteractionDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiFindInteractionDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiFindInteractionDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIFindInteractionDelegate`, which a type conforms to through an adapter: `AnyUiFindInteractionDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIFindInteractionDelegate")
)]
pub trait UiFindInteractionDelegate: Sized + 'static {
    /// `UIKit.UIFindInteractionDelegate.findInteraction(_:didBegin:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "findInteraction(_:didBegin:)")
    )]
    fn find_interaction_did_begin(
        &self,
        main: MainThread,
        interaction: UiFindInteraction,
        session: UiFindSession,
    ) {
        let _ = (interaction, session);
        main.never()
    }

    /// `UIKit.UIFindInteractionDelegate.findInteraction(_:didEnd:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "findInteraction(_:didEnd:)")
    )]
    fn find_interaction_did_end(
        &self,
        main: MainThread,
        interaction: UiFindInteraction,
        session: UiFindSession,
    ) {
        let _ = (interaction, session);
        main.never()
    }

    /// `UIKit.UIFindInteractionDelegate.findInteraction(_:sessionFor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "findInteraction(_:sessionFor:)")
    )]
    fn find_interaction_session_for(
        &self,
        main: MainThread,
        interaction: UiFindInteraction,
        view: UiView,
    ) -> Option<UiFindSession>;
}
