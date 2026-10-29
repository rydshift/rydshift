// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSceneSessionActivationRequest {
    /// `UIKit.UISceneSessionActivationRequest.role`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "role"))]
    pub fn role(&self) -> UiSceneSessionRole {
        match self.absent {}
    }

    /// `UIKit.UISceneSessionActivationRequest.session`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "session"))]
    pub fn session(&self) -> Option<UiSceneSession> {
        match self.absent {}
    }

    /// `UIKit.UISceneSessionActivationRequest.userActivity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "userActivity"))]
    pub fn user_activity(&self) -> Option<NsUserActivity> {
        match self.absent {}
    }

    /// Sets `UIKit.UISceneSessionActivationRequest.userActivity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "userActivity", set))]
    pub fn set_user_activity(&mut self, value: Option<&NsUserActivity>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISceneSessionActivationRequest.options`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "options"))]
    pub fn options(&self) -> Option<UiSceneActivationRequestOptions> {
        match self.absent {}
    }

    /// Sets `UIKit.UISceneSessionActivationRequest.options`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "options", set))]
    pub fn set_options(&mut self, value: Option<&UiSceneActivationRequestOptions>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISceneSessionActivationRequest.init(role:userActivity:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(role:userActivity:options:)")
    )]
    pub fn with_role_user_activity_options(
        platform: Platform,
        role: &UiSceneSessionRole,
        user_activity: Option<&NsUserActivity>,
        options: Option<&UiSceneActivationRequestOptions>,
    ) -> UiSceneSessionActivationRequest {
        let _ = (role, user_activity, options);
        platform.never()
    }

    /// `UIKit.UISceneSessionActivationRequest.init(session:userActivity:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(session:userActivity:options:)")
    )]
    pub fn with_session_user_activity_options(
        platform: Platform,
        session: &UiSceneSession,
        user_activity: Option<&NsUserActivity>,
        options: Option<&UiSceneActivationRequestOptions>,
    ) -> UiSceneSessionActivationRequest {
        let _ = (session, user_activity, options);
        platform.never()
    }

    /// `UIKit.UISceneSessionActivationRequest.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `UIKit.UISceneSession.Role`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UISceneSession.Role")
)]
pub struct UiSceneSessionRole {
    pub(crate) absent: Absent,
}

impl Clone for UiSceneSessionRole {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiSceneSessionRole {
    /// `UIKit.UISceneSession.Role.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> UiSceneSessionRole {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UISceneSession.Role.windowApplication`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "windowApplication", main_actor)
    )]
    pub fn window_application(main: MainThread) -> UiSceneSessionRole {
        main.never()
    }

    /// `UIKit.UISceneSession.Role.windowExternalDisplayNonInteractive`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "windowExternalDisplayNonInteractive", main_actor)
    )]
    pub fn window_external_display_non_interactive(main: MainThread) -> UiSceneSessionRole {
        main.never()
    }

    /// `UIKit.UISceneSession.Role.windowAssistiveAccessApplication`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "windowAssistiveAccessApplication",
            main_actor,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn window_assistive_access_application(
        main: MainThread,
        since: SinceIos26_0Catalyst26_0,
    ) -> UiSceneSessionRole {
        let _ = since;
        main.never()
    }
}

/// `UIKit.UISceneSizeRestrictions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISceneSizeRestrictions", main_actor)
)]
pub struct UiSceneSizeRestrictions {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSceneSizeRestrictions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSceneSizeRestrictions {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISceneSizeRestrictions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSceneSizeRestrictions> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSceneSizeRestrictions) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSceneSizeRestrictions {
    /// `UIKit.UISceneSizeRestrictions.minimumSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumSize"))]
    pub fn minimum_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `UIKit.UISceneSizeRestrictions.minimumSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumSize", set))]
    pub fn set_minimum_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISceneSizeRestrictions.maximumSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumSize"))]
    pub fn maximum_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `UIKit.UISceneSizeRestrictions.maximumSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumSize", set))]
    pub fn set_maximum_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISceneSizeRestrictions.allowsFullScreen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsFullScreen"))]
    pub fn allows_full_screen(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISceneSizeRestrictions.allowsFullScreen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsFullScreen", set))]
    pub fn set_allows_full_screen(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISceneSizeRestrictions.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSceneSizeRestrictions {
        main.never()
    }
}
