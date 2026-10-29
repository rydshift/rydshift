// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UIWindowScene.ActivationInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIWindowScene.ActivationInteraction", main_actor)
)]
pub struct UiWindowSceneActivationInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiWindowSceneActivationInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiWindowSceneActivationInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIWindowScene.ActivationInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiWindowSceneActivationInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiWindowSceneActivationInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiWindowSceneActivationInteraction {
    /// `UIKit.UIWindowScene.ActivationInteraction.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.ActivationInteraction.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.ActivationInteraction.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}

/// `UIKit.UIWindowScene.ActivationRequestOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIWindowScene.ActivationRequestOptions", main_actor)
)]
pub struct UiWindowSceneActivationRequestOptions {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiWindowSceneActivationRequestOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiWindowSceneActivationRequestOptions {
    /// The value as a `UIKit.UIScene.ActivationRequestOptions`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_scene_activation_request_options(&self) -> UiSceneActivationRequestOptions {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIWindowScene.ActivationRequestOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiWindowSceneActivationRequestOptions> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiWindowSceneActivationRequestOptions) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiWindowSceneActivationRequestOptions {
    /// `UIKit.UIWindowScene.ActivationRequestOptions.placement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "placement"))]
    pub fn placement(&self) -> Option<AnyUiWindowScenePlacement> {
        match self.absent {}
    }

    /// Sets `UIKit.UIWindowScene.ActivationRequestOptions.placement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "placement", set))]
    pub fn set_placement(&self, value: Option<&AnyUiWindowScenePlacement>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.ActivationRequestOptions.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiWindowSceneActivationRequestOptions {
        main.never()
    }
}

/// `any UIKit.UIWindowSceneDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIWindowSceneDelegate", main_actor)
)]
pub struct AnyUiWindowSceneDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiWindowSceneDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiWindowSceneDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiWindowSceneDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}
