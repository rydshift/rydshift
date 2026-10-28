// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIScene.ActivationRequestOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIScene.ActivationRequestOptions", main_actor)
)]
pub struct UiSceneActivationRequestOptions {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSceneActivationRequestOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSceneActivationRequestOptions {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIScene.ActivationRequestOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSceneActivationRequestOptions> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSceneActivationRequestOptions) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSceneActivationRequestOptions {
    /// `UIKit.UIScene.ActivationRequestOptions.requestingScene`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "requestingScene"))]
    pub fn requesting_scene(&self) -> Option<UiScene> {
        match self.absent {}
    }

    /// Sets `UIKit.UIScene.ActivationRequestOptions.requestingScene`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "requestingScene", set))]
    pub fn set_requesting_scene(&self, value: Option<&UiScene>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScene.ActivationRequestOptions.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSceneActivationRequestOptions {
        main.never()
    }
}

/// `UIKit.UIScene.ActivationState`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIScene.ActivationState"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiSceneActivationState(pub isize);

impl UiSceneActivationState {
    /// `UIKit.UIScene.ActivationState.unattached`.
    pub const UNATTACHED: UiSceneActivationState = UiSceneActivationState(-1);

    /// `UIKit.UIScene.ActivationState.foregroundActive`.
    pub const FOREGROUND_ACTIVE: UiSceneActivationState = UiSceneActivationState(0);

    /// `UIKit.UIScene.ActivationState.foregroundInactive`.
    pub const FOREGROUND_INACTIVE: UiSceneActivationState = UiSceneActivationState(1);

    /// `UIKit.UIScene.ActivationState.background`.
    pub const BACKGROUND: UiSceneActivationState = UiSceneActivationState(2);
}

/// `UIKit.UISceneCaptureState`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UISceneCaptureState"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiSceneCaptureState(pub isize);

impl UiSceneCaptureState {
    /// `UIKit.UISceneCaptureState.unspecified`.
    pub const UNSPECIFIED: UiSceneCaptureState = UiSceneCaptureState(-1);

    /// `UIKit.UISceneCaptureState.inactive`.
    pub const INACTIVE: UiSceneCaptureState = UiSceneCaptureState(0);

    /// `UIKit.UISceneCaptureState.active`.
    pub const ACTIVE: UiSceneCaptureState = UiSceneCaptureState(1);
}

/// `UIKit.UISceneConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISceneConfiguration", main_actor)
)]
pub struct UiSceneConfiguration {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSceneConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSceneConfiguration {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISceneConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSceneConfiguration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSceneConfiguration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSceneConfiguration {
    /// `UIKit.UISceneConfiguration.init(name:sessionRole:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:sessionRole:)"))]
    pub fn with_name_session_role(
        main: MainThread,
        name: Option<&str>,
        session_role: &UiSceneSessionRole,
    ) -> UiSceneConfiguration {
        let _ = (name, session_role);
        main.never()
    }

    /// `UIKit.UISceneConfiguration.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UISceneConfiguration.role`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "role"))]
    pub fn role(&self) -> UiSceneSessionRole {
        match self.absent {}
    }

    /// `UIKit.UISceneConfiguration.storyboard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "storyboard"))]
    pub fn storyboard(&self) -> Option<UiStoryboard> {
        match self.absent {}
    }

    /// Sets `UIKit.UISceneConfiguration.storyboard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "storyboard", set))]
    pub fn set_storyboard(&self, value: Option<&UiStoryboard>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISceneConfiguration.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiSceneConfiguration> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UISceneConfiguration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSceneConfiguration {
        main.never()
    }

    /// `UIKit.UISceneConfiguration.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UISceneConfiguration.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(main: MainThread) -> bool {
        main.never()
    }
}
