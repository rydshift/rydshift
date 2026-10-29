// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiScreen {
    /// `UIKit.UIScreen.bounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounds"))]
    pub fn bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.UIScreen.scale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scale"))]
    pub fn scale(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIScreen.availableModes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "availableModes"))]
    pub fn available_modes(&self) -> Vec<UiScreenMode> {
        match self.absent {}
    }

    /// `UIKit.UIScreen.preferredMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredMode"))]
    pub fn preferred_mode(&self) -> Option<UiScreenMode> {
        match self.absent {}
    }

    /// `UIKit.UIScreen.currentMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentMode"))]
    pub fn current_mode(&self) -> Option<UiScreenMode> {
        match self.absent {}
    }

    /// Sets `UIKit.UIScreen.currentMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentMode", set))]
    pub fn set_current_mode(&self, value: Option<&UiScreenMode>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScreen.overscanCompensation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "overscanCompensation"))]
    pub fn overscan_compensation(&self) -> UiScreenOverscanCompensation {
        match self.absent {}
    }

    /// Sets `UIKit.UIScreen.overscanCompensation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "overscanCompensation", set))]
    pub fn set_overscan_compensation(&self, value: UiScreenOverscanCompensation) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScreen.overscanCompensationInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "overscanCompensationInsets")
    )]
    pub fn overscan_compensation_insets(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// `UIKit.UIScreen.mirrored`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mirrored"))]
    pub fn mirrored(&self) -> Option<UiScreen> {
        match self.absent {}
    }
}
