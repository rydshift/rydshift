// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UIScene.ConnectionOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIScene.ConnectionOptions", main_actor)
)]
pub struct UiSceneConnectionOptions {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSceneConnectionOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSceneConnectionOptions {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIScene.ConnectionOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSceneConnectionOptions> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSceneConnectionOptions) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSceneConnectionOptions {
    /// `UIKit.UIScene.ConnectionOptions.sourceApplication`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceApplication"))]
    pub fn source_application(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIScene.ConnectionOptions.handoffUserActivityType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "handoffUserActivityType"))]
    pub fn handoff_user_activity_type(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIScene.ConnectionOptions.shortcutItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shortcutItem"))]
    pub fn shortcut_item(&self) -> Option<UiApplicationShortcutItem> {
        match self.absent {}
    }
}

/// `UIKit.UISceneDestructionRequestOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISceneDestructionRequestOptions", main_actor)
)]
pub struct UiSceneDestructionRequestOptions {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSceneDestructionRequestOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSceneDestructionRequestOptions {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISceneDestructionRequestOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSceneDestructionRequestOptions> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSceneDestructionRequestOptions) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSceneDestructionRequestOptions {
    /// `UIKit.UISceneDestructionRequestOptions.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSceneDestructionRequestOptions {
        main.never()
    }
}
