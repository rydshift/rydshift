// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiUpdateLink {
    /// `UIKit.UIUpdateLink.init(windowScene:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(windowScene:)", available = "iOS 18.0")
    )]
    pub fn with_window_scene(main: MainThread, window_scene: &UiWindowScene) -> UiUpdateLink {
        let _ = window_scene;
        main.never()
    }

    /// `UIKit.UIUpdateLink.init(view:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(view:)", available = "iOS 18.0")
    )]
    pub fn with_view(main: MainThread, view: &UiView) -> UiUpdateLink {
        let _ = view;
        main.never()
    }

    /// `UIKit.UIUpdateLink.addAction(to:handler:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "addAction(to:handler:)",
            available = "iOS 18.0",
            callback = "main"
        )
    )]
    pub fn add_action_to_handler(
        &self,
        phase: &UiUpdateActionPhase,
        handler: Box<dyn FnMut(UiUpdateLink, UiUpdateInfo)>,
    ) {
        let _ = (phase, handler);
        match self.absent {}
    }

    /// `UIKit.UIUpdateLink.isEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isEnabled", available = "iOS 18.0")
    )]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIUpdateLink.isEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isEnabled", set, available = "iOS 18.0")
    )]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIUpdateLink.requiresContinuousUpdates`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "requiresContinuousUpdates", available = "iOS 18.0")
    )]
    pub fn requires_continuous_updates(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIUpdateLink.requiresContinuousUpdates`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "requiresContinuousUpdates", set, available = "iOS 18.0")
    )]
    pub fn set_requires_continuous_updates(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIUpdateLink.wantsLowLatencyEventDispatch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "wantsLowLatencyEventDispatch", available = "iOS 18.0")
    )]
    pub fn wants_low_latency_event_dispatch(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIUpdateLink.wantsLowLatencyEventDispatch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "wantsLowLatencyEventDispatch",
            set,
            available = "iOS 18.0"
        )
    )]
    pub fn set_wants_low_latency_event_dispatch(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIUpdateLink.wantsImmediatePresentation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "wantsImmediatePresentation", available = "iOS 18.0")
    )]
    pub fn wants_immediate_presentation(&self) -> bool {
        match self.absent {}
    }
}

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
