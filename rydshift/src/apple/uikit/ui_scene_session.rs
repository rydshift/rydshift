// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UISceneSession`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISceneSession", main_actor)
)]
pub struct UiSceneSession {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSceneSession {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSceneSession {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISceneSession`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSceneSession> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSceneSession) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSceneSession {
    /// `UIKit.UISceneSession.scene`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scene"))]
    pub fn scene(&self) -> Option<UiScene> {
        match self.absent {}
    }

    /// `UIKit.UISceneSession.role`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "role"))]
    pub fn role(&self) -> UiSceneSessionRole {
        match self.absent {}
    }

    /// `UIKit.UISceneSession.configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configuration"))]
    pub fn configuration(&self) -> UiSceneConfiguration {
        match self.absent {}
    }

    /// `UIKit.UISceneSession.persistentIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "persistentIdentifier"))]
    pub fn persistent_identifier(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UISceneSession.stateRestorationActivity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stateRestorationActivity"))]
    pub fn state_restoration_activity(&self) -> Option<NsUserActivity> {
        match self.absent {}
    }

    /// Sets `UIKit.UISceneSession.stateRestorationActivity`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "stateRestorationActivity", set)
    )]
    pub fn set_state_restoration_activity(&self, value: Option<&NsUserActivity>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISceneSession.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiSceneSession> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UISceneSession.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSceneSession {
        main.never()
    }

    /// `UIKit.UISceneSession.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UISceneSession.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(main: MainThread) -> bool {
        main.never()
    }
}

/// `UIKit.UISceneSessionActivationRequest`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UISceneSessionActivationRequest")
)]
pub struct UiSceneSessionActivationRequest {
    pub(crate) absent: Absent,
}

impl Clone for UiSceneSessionActivationRequest {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
