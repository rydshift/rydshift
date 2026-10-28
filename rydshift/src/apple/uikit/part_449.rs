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

/// `any UIKit.UIUserActivityRestoring`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIUserActivityRestoring", main_actor)
)]
pub struct AnyUiUserActivityRestoring {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiUserActivityRestoring {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiUserActivityRestoring {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiUserActivityRestoring) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiUserActivityRestoring {
    /// An object that conforms to `UIKit.UIUserActivityRestoring` by `value`'s impl of `UiUserActivityRestoring`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiUserActivityRestoring>(
        main: MainThread,
        value: T,
    ) -> AnyUiUserActivityRestoring {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIUserActivityRestoring`, which a type conforms to through an adapter: `AnyUiUserActivityRestoring::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIUserActivityRestoring")
)]
pub trait UiUserActivityRestoring: Sized + 'static {
    /// `UIKit.UIUserActivityRestoring.restoreUserActivityState(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "restoreUserActivityState(_:)")
    )]
    fn restore_user_activity_state(&self, main: MainThread, user_activity: NsUserActivity);
}

/// `UIKit.UIUserInterfaceActiveAppearance`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIUserInterfaceActiveAppearance")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiUserInterfaceActiveAppearance(pub isize);

impl UiUserInterfaceActiveAppearance {
    /// `UIKit.UIUserInterfaceActiveAppearance.unspecified`.
    pub const UNSPECIFIED: UiUserInterfaceActiveAppearance = UiUserInterfaceActiveAppearance(-1);

    /// `UIKit.UIUserInterfaceActiveAppearance.inactive`.
    pub const INACTIVE: UiUserInterfaceActiveAppearance = UiUserInterfaceActiveAppearance(0);

    /// `UIKit.UIUserInterfaceActiveAppearance.active`.
    pub const ACTIVE: UiUserInterfaceActiveAppearance = UiUserInterfaceActiveAppearance(1);
}

/// `UIKit.UIUserInterfaceIdiom`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIUserInterfaceIdiom"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiUserInterfaceIdiom(pub isize);

impl UiUserInterfaceIdiom {
    /// `UIKit.UIUserInterfaceIdiom.unspecified`.
    pub const UNSPECIFIED: UiUserInterfaceIdiom = UiUserInterfaceIdiom(-1);

    /// `UIKit.UIUserInterfaceIdiom.phone`.
    pub const PHONE: UiUserInterfaceIdiom = UiUserInterfaceIdiom(0);

    /// `UIKit.UIUserInterfaceIdiom.pad`.
    pub const PAD: UiUserInterfaceIdiom = UiUserInterfaceIdiom(1);

    /// `UIKit.UIUserInterfaceIdiom.tv`.
    pub const TV: UiUserInterfaceIdiom = UiUserInterfaceIdiom(2);

    /// `UIKit.UIUserInterfaceIdiom.carPlay`.
    pub const CAR_PLAY: UiUserInterfaceIdiom = UiUserInterfaceIdiom(3);

    /// `UIKit.UIUserInterfaceIdiom.mac`.
    pub const MAC: UiUserInterfaceIdiom = UiUserInterfaceIdiom(5);

    /// `UIKit.UIUserInterfaceIdiom.vision`.
    pub const VISION: UiUserInterfaceIdiom = UiUserInterfaceIdiom(6);
}

/// `UIKit.UIUserInterfaceLayoutDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIUserInterfaceLayoutDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiUserInterfaceLayoutDirection(pub isize);

impl UiUserInterfaceLayoutDirection {
    /// `UIKit.UIUserInterfaceLayoutDirection.leftToRight`.
    pub const LEFT_TO_RIGHT: UiUserInterfaceLayoutDirection = UiUserInterfaceLayoutDirection(0);

    /// `UIKit.UIUserInterfaceLayoutDirection.rightToLeft`.
    pub const RIGHT_TO_LEFT: UiUserInterfaceLayoutDirection = UiUserInterfaceLayoutDirection(1);
}

/// `UIKit.UIUserInterfaceLevel`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIUserInterfaceLevel"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiUserInterfaceLevel(pub isize);

impl UiUserInterfaceLevel {
    /// `UIKit.UIUserInterfaceLevel.unspecified`.
    pub const UNSPECIFIED: UiUserInterfaceLevel = UiUserInterfaceLevel(-1);

    /// `UIKit.UIUserInterfaceLevel.base`.
    pub const BASE: UiUserInterfaceLevel = UiUserInterfaceLevel(0);

    /// `UIKit.UIUserInterfaceLevel.elevated`.
    pub const ELEVATED: UiUserInterfaceLevel = UiUserInterfaceLevel(1);
}

/// `UIKit.UIUserInterfaceSizeClass`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIUserInterfaceSizeClass"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiUserInterfaceSizeClass(pub isize);
