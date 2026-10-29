// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIScene.SystemProtectionManager`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIScene.SystemProtectionManager", main_actor)
)]
pub struct UiSceneSystemProtectionManager {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSceneSystemProtectionManager {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSceneSystemProtectionManager {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIScene.SystemProtectionManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSceneSystemProtectionManager> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSceneSystemProtectionManager) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSceneSystemProtectionManager {
    /// `UIKit.UIScene.SystemProtectionManager.isUserAuthenticationEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isUserAuthenticationEnabled")
    )]
    pub fn is_user_authentication_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIScene.SystemProtectionManager.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSceneSystemProtectionManager {
        main.never()
    }
}

/// `UIKit.UISceneWindowingBehaviors`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISceneWindowingBehaviors", main_actor)
)]
pub struct UiSceneWindowingBehaviors {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSceneWindowingBehaviors {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSceneWindowingBehaviors {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISceneWindowingBehaviors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSceneWindowingBehaviors> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSceneWindowingBehaviors) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSceneWindowingBehaviors {
    /// `UIKit.UISceneWindowingBehaviors.isClosable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isClosable"))]
    pub fn is_closable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISceneWindowingBehaviors.isClosable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isClosable", set))]
    pub fn set_is_closable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISceneWindowingBehaviors.isMiniaturizable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMiniaturizable"))]
    pub fn is_miniaturizable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISceneWindowingBehaviors.isMiniaturizable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMiniaturizable", set))]
    pub fn set_is_miniaturizable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISceneWindowingBehaviors.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSceneWindowingBehaviors {
        main.never()
    }
}

/// `UIKit.UIScreen`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIScreen", main_actor))]
pub struct UiScreen {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiScreen {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiScreen {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIScreen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiScreen> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiScreen) -> bool {
        let _ = other;
        match self.absent {}
    }
}
