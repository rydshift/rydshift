// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiWindowLevel {
    /// `UIKit.UIWindow.Level.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", main_actor))]
    pub fn new(main: MainThread, raw_value: f64) -> UiWindowLevel {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UIWindow.Level.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: f64) -> UiWindowLevel {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UIWindow.Level.normal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "normal", main_actor))]
    pub fn normal(main: MainThread) -> UiWindowLevel {
        main.never()
    }

    /// `UIKit.UIWindow.Level.alert`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alert", main_actor))]
    pub fn alert(main: MainThread) -> UiWindowLevel {
        main.never()
    }

    /// `UIKit.UIWindow.Level.statusBar`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "statusBar", main_actor)
    )]
    pub fn status_bar(main: MainThread) -> UiWindowLevel {
        main.never()
    }
}

/// `UIKit.UIWindowScene`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIWindowScene", main_actor)
)]
pub struct UiWindowScene {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiWindowScene {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiWindowScene {
    /// The value as a `UIKit.UIScene`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_scene(&self) -> UiScene {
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

    /// The value, where `object` is a `UIKit.UIWindowScene`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiWindowScene> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiWindowScene) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiWindowScene {
    /// `UIKit.UIWindowScene.unregisterForTraitChanges(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "unregisterForTraitChanges(_:)")
    )]
    pub fn unregister_for_trait_changes(&self, registration: &AnyUiTraitChangeRegistration) {
        let _ = registration;
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.traitOverrides`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitOverrides"))]
    pub fn trait_overrides(&self) -> UiTraitOverrides {
        match self.absent {}
    }

    /// Sets `UIKit.UIWindowScene.traitOverrides`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitOverrides", set))]
    pub fn set_trait_overrides(&self, value: &UiTraitOverrides) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.focusSystem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusSystem"))]
    pub fn focus_system(&self) -> Option<UiFocusSystem> {
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.screen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "screen"))]
    pub fn screen(&self) -> UiScreen {
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.traitCollection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitCollection"))]
    pub fn trait_collection(&self) -> UiTraitCollection {
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.effectiveGeometry`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "effectiveGeometry"))]
    pub fn effective_geometry(&self) -> UiWindowSceneGeometry {
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.sizeRestrictions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sizeRestrictions"))]
    pub fn size_restrictions(&self) -> Option<UiSceneSizeRestrictions> {
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.windows`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "windows"))]
    pub fn windows(&self) -> Vec<UiWindow> {
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.keyWindow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyWindow"))]
    pub fn key_window(&self) -> Option<UiWindow> {
        match self.absent {}
    }
}

impl UiWindowScene {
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
