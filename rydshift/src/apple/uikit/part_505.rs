// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiWindowScene {
    /// `UIKit.UIWindowScene.keyWindow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyWindow"))]
    pub fn key_window(&self) -> Option<UiWindow> {
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.activityItemsConfigurationSource`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "activityItemsConfigurationSource")
    )]
    pub fn activity_items_configuration_source(
        &self,
    ) -> Option<AnyUiActivityItemsConfigurationProviding> {
        match self.absent {}
    }

    /// Sets `UIKit.UIWindowScene.activityItemsConfigurationSource`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "activityItemsConfigurationSource", set)
    )]
    pub fn set_activity_items_configuration_source(
        &self,
        value: Option<&AnyUiActivityItemsConfigurationProviding>,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.windowingBehaviors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "windowingBehaviors"))]
    pub fn windowing_behaviors(&self) -> Option<UiSceneWindowingBehaviors> {
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.isFullScreen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFullScreen"))]
    pub fn is_full_screen(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.focusSystem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusSystem"))]
    pub fn focus_system(&self) -> Option<UiFocusSystem> {
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.titlebar`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titlebar", available = "macCatalyst 18.0")
    )]
    pub fn titlebar(&self) -> Option<UiTitlebar> {
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.init(session:connectionOptions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(session:connectionOptions:)")
    )]
    pub fn with_session_connection_options(
        main: MainThread,
        session: &UiSceneSession,
        connection_options: &UiSceneConnectionOptions,
    ) -> UiWindowScene {
        let _ = (session, connection_options);
        main.never()
    }

    /// `UIKit.UIWindowScene.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiWindowScene {
        main.never()
    }
}

/// `UIKit.UIWindowScene.ActivationAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIWindowScene.ActivationAction", main_actor)
)]
pub struct UiWindowSceneActivationAction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiWindowSceneActivationAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiWindowSceneActivationAction {
    /// The value as a `UIKit.UIAction`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_action(&self) -> UiAction {
        match self.absent {}
    }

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

    /// The value, where `object` is a `UIKit.UIWindowScene.ActivationAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiWindowSceneActivationAction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiWindowSceneActivationAction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiWindowSceneActivationAction {
    /// `UIKit.UIWindowScene.ActivationAction.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIWindowScene.ActivationAction.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.ActivationAction.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiWindowSceneActivationAction> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIWindowScene.ActivationAction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiWindowSceneActivationAction {
        main.never()
    }
}

/// `UIKit.UIWindowScene.ActivationConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIWindowScene.ActivationConfiguration", main_actor)
)]
pub struct UiWindowSceneActivationConfiguration {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiWindowSceneActivationConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiWindowSceneActivationConfiguration {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIWindowScene.ActivationConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiWindowSceneActivationConfiguration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiWindowSceneActivationConfiguration) -> bool {
        let _ = other;
        match self.absent {}
    }
}
