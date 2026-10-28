// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiWindowScene {
    /// `UIKit.UIWindowScene.isFullScreen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFullScreen"))]
    pub fn is_full_screen(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.screenshotService`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "screenshotService"))]
    pub fn screenshot_service(&self) -> Option<UiScreenshotService> {
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.statusBarManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "statusBarManager"))]
    pub fn status_bar_manager(&self) -> Option<UiStatusBarManager> {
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

impl UiWindowSceneActivationConfiguration {
    /// `UIKit.UIWindowScene.ActivationConfiguration.init(userActivity:options:preview:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(userActivity:options:preview:)")
    )]
    pub fn with_user_activity_options_preview(
        main: MainThread,
        user_activity: &NsUserActivity,
        options: Option<&UiWindowSceneActivationRequestOptions>,
        preview: Option<&UiTargetedPreview>,
    ) -> UiWindowSceneActivationConfiguration {
        let _ = (user_activity, options, preview);
        main.never()
    }

    /// `UIKit.UIWindowScene.ActivationConfiguration.userActivity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "userActivity"))]
    pub fn user_activity(&self) -> NsUserActivity {
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.ActivationConfiguration.options`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "options"))]
    pub fn options(&self) -> Option<UiWindowSceneActivationRequestOptions> {
        match self.absent {}
    }

    /// Sets `UIKit.UIWindowScene.ActivationConfiguration.options`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "options", set))]
    pub fn set_options(&self, value: Option<&UiWindowSceneActivationRequestOptions>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.ActivationConfiguration.preview`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preview"))]
    pub fn preview(&self) -> Option<UiTargetedPreview> {
        match self.absent {}
    }

    /// Sets `UIKit.UIWindowScene.ActivationConfiguration.preview`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preview", set))]
    pub fn set_preview(&self, value: Option<&UiTargetedPreview>) {
        let _ = value;
        match self.absent {}
    }
}
