// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiUpdateLink {
    /// Sets `UIKit.UIUpdateLink.wantsImmediatePresentation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "wantsImmediatePresentation", set, available = "iOS 18.0")
    )]
    pub fn set_wants_immediate_presentation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIUpdateLink.currentUpdateInfo()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "currentUpdateInfo()", available = "iOS 18.0")
    )]
    pub fn current_update_info(&self) -> Option<UiUpdateInfo> {
        match self.absent {}
    }

    /// `UIKit.UIUpdateLink.addAction(handler:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "addAction(handler:)",
            available = "iOS 18.0",
            callback = "main"
        )
    )]
    pub fn add_action_handler(&self, handler: Box<dyn FnMut(UiUpdateLink, UiUpdateInfo)>) {
        let _ = handler;
        match self.absent {}
    }

    /// `UIKit.UIUpdateLink.init(windowScene:actionHandler:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(windowScene:actionHandler:)",
            available = "iOS 18.0",
            callback = "main"
        )
    )]
    pub fn with_window_scene_action_handler(
        main: MainThread,
        window_scene: &UiWindowScene,
        handler: Box<dyn FnMut(UiUpdateLink, UiUpdateInfo)>,
    ) -> UiUpdateLink {
        let _ = (window_scene, handler);
        main.never()
    }

    /// `UIKit.UIUpdateLink.init(view:actionHandler:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(view:actionHandler:)",
            available = "iOS 18.0",
            callback = "main"
        )
    )]
    pub fn with_view_action_handler(
        main: MainThread,
        view: &UiView,
        handler: Box<dyn FnMut(UiUpdateLink, UiUpdateInfo)>,
    ) -> UiUpdateLink {
        let _ = (view, handler);
        main.never()
    }
}

/// `UIKit.UIUserInterfaceActiveAppearance`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIUserInterfaceActiveAppearance")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiUserInterfaceActiveAppearance {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "inactive"))]
    Inactive,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "active"))]
    Active,
}

/// `UIKit.UIUserInterfaceIdiom`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIUserInterfaceIdiom"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiUserInterfaceIdiom {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "phone"))]
    Phone,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "pad"))]
    Pad,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tv"))]
    Tv,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "carPlay"))]
    CarPlay,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "mac"))]
    Mac,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "vision"))]
    Vision,
}

/// `UIKit.UIUserInterfaceLayoutDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIUserInterfaceLayoutDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiUserInterfaceLayoutDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leftToRight"))]
    LeftToRight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rightToLeft"))]
    RightToLeft,
}

/// `UIKit.UIUserInterfaceLevel`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIUserInterfaceLevel"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiUserInterfaceLevel {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "base"))]
    Base,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "elevated"))]
    Elevated,
}

/// `UIKit.UIUserInterfaceSizeClass`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIUserInterfaceSizeClass")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiUserInterfaceSizeClass {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "compact"))]
    Compact,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "regular"))]
    Regular,
}

/// `UIKit.UIUserInterfaceStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIUserInterfaceStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiUserInterfaceStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "light"))]
    Light,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "dark"))]
    Dark,
}

/// `UIKit.UIVibrancyEffect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIVibrancyEffect", main_actor)
)]
pub struct UiVibrancyEffect {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiVibrancyEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiVibrancyEffect {
    /// The value as a `UIKit.UIVisualEffect`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_visual_effect(&self) -> UiVisualEffect {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIVibrancyEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiVibrancyEffect> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiVibrancyEffect) -> bool {
        let _ = other;
        match self.absent {}
    }
}
