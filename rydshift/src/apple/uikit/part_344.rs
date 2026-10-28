// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiUpdateInfo {
    /// `UIKit.UIUpdateInfo.current(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "current(for:)", available = "iOS 18.0")
    )]
    pub fn current_for_ui_window_scene(
        main: MainThread,
        window_scene: &UiWindowScene,
    ) -> Option<UiUpdateInfo> {
        let _ = window_scene;
        main.never()
    }

    /// `UIKit.UIUpdateInfo.current(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "current(for:)", available = "iOS 18.0")
    )]
    pub fn current_for_ui_view(main: MainThread, view: &UiView) -> Option<UiUpdateInfo> {
        let _ = view;
        main.never()
    }

    /// `UIKit.UIUpdateInfo.modelTime`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "modelTime", available = "iOS 18.0")
    )]
    pub fn model_time(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIUpdateInfo.completionDeadlineTime`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "completionDeadlineTime", available = "iOS 18.0")
    )]
    pub fn completion_deadline_time(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIUpdateInfo.estimatedPresentationTime`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "estimatedPresentationTime", available = "iOS 18.0")
    )]
    pub fn estimated_presentation_time(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIUpdateInfo.isImmediatePresentationExpected`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isImmediatePresentationExpected", available = "iOS 18.0")
    )]
    pub fn is_immediate_presentation_expected(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIUpdateInfo.isLowLatencyEventDispatchConfirmed`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isLowLatencyEventDispatchConfirmed",
            available = "iOS 18.0"
        )
    )]
    pub fn is_low_latency_event_dispatch_confirmed(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIUpdateInfo.isPerformingLowLatencyPhases`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isPerformingLowLatencyPhases", available = "iOS 18.0")
    )]
    pub fn is_performing_low_latency_phases(&self) -> bool {
        match self.absent {}
    }
}

/// `UIKit.UIUpdateLink`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIUpdateLink", main_actor, available = "iOS 18.0")
)]
pub struct UiUpdateLink {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiUpdateLink {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiUpdateLink {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIUpdateLink`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiUpdateLink> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiUpdateLink) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
