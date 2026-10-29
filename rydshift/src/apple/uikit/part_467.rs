// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTransitionContextViewControllerKey {
    /// `UIKit.UITransitionContextViewControllerKey.from`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "from"))]
    pub fn from(platform: Platform) -> UiTransitionContextViewControllerKey {
        platform.never()
    }

    /// `UIKit.UITransitionContextViewControllerKey.to`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "to"))]
    pub fn to(platform: Platform) -> UiTransitionContextViewControllerKey {
        platform.never()
    }

    /// `UIKit.UITransitionContextViewControllerKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> UiTransitionContextViewControllerKey {
        let _ = raw_value;
        platform.never()
    }
}

/// `UIKit.UITransitionContextViewKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UITransitionContextViewKey")
)]
pub struct UiTransitionContextViewKey {
    pub(crate) absent: Absent,
}

impl Clone for UiTransitionContextViewKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTransitionContextViewKey {
    /// `UIKit.UITransitionContextViewKey.from`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "from"))]
    pub fn from(platform: Platform) -> UiTransitionContextViewKey {
        platform.never()
    }

    /// `UIKit.UITransitionContextViewKey.to`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "to"))]
    pub fn to(platform: Platform) -> UiTransitionContextViewKey {
        platform.never()
    }

    /// `UIKit.UITransitionContextViewKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UiTransitionContextViewKey {
        let _ = raw_value;
        platform.never()
    }
}

/// `UIKit.UIUpdateActionPhase`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "UIKit.UIUpdateActionPhase",
        main_actor,
        available = "iOS 18.0"
    )
)]
pub struct UiUpdateActionPhase {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiUpdateActionPhase {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiUpdateActionPhase {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIUpdateActionPhase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiUpdateActionPhase> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiUpdateActionPhase) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiUpdateActionPhase {
    /// `UIKit.UIUpdateActionPhase.afterUpdateScheduled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "afterUpdateScheduled", available = "iOS 18.0")
    )]
    pub fn after_update_scheduled(main: MainThread) -> UiUpdateActionPhase {
        main.never()
    }

    /// `UIKit.UIUpdateActionPhase.beforeEventDispatch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "beforeEventDispatch", available = "iOS 18.0")
    )]
    pub fn before_event_dispatch(main: MainThread) -> UiUpdateActionPhase {
        main.never()
    }

    /// `UIKit.UIUpdateActionPhase.afterEventDispatch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "afterEventDispatch", available = "iOS 18.0")
    )]
    pub fn after_event_dispatch(main: MainThread) -> UiUpdateActionPhase {
        main.never()
    }

    /// `UIKit.UIUpdateActionPhase.beforeCADisplayLinkDispatch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "beforeCADisplayLinkDispatch",
            available = "iOS 18.0"
        )
    )]
    pub fn before_ca_display_link_dispatch(main: MainThread) -> UiUpdateActionPhase {
        main.never()
    }

    /// `UIKit.UIUpdateActionPhase.afterCADisplayLinkDispatch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "afterCADisplayLinkDispatch",
            available = "iOS 18.0"
        )
    )]
    pub fn after_ca_display_link_dispatch(main: MainThread) -> UiUpdateActionPhase {
        main.never()
    }

    /// `UIKit.UIUpdateActionPhase.beforeCATransactionCommit`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "beforeCATransactionCommit",
            available = "iOS 18.0"
        )
    )]
    pub fn before_ca_transaction_commit(main: MainThread) -> UiUpdateActionPhase {
        main.never()
    }

    /// `UIKit.UIUpdateActionPhase.afterCATransactionCommit`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "afterCATransactionCommit", available = "iOS 18.0")
    )]
    pub fn after_ca_transaction_commit(main: MainThread) -> UiUpdateActionPhase {
        main.never()
    }

    /// `UIKit.UIUpdateActionPhase.beforeLowLatencyEventDispatch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "beforeLowLatencyEventDispatch",
            available = "iOS 18.0"
        )
    )]
    pub fn before_low_latency_event_dispatch(main: MainThread) -> UiUpdateActionPhase {
        main.never()
    }

    /// `UIKit.UIUpdateActionPhase.afterLowLatencyEventDispatch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "afterLowLatencyEventDispatch",
            available = "iOS 18.0"
        )
    )]
    pub fn after_low_latency_event_dispatch(main: MainThread) -> UiUpdateActionPhase {
        main.never()
    }

    /// `UIKit.UIUpdateActionPhase.beforeLowLatencyCATransactionCommit`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "beforeLowLatencyCATransactionCommit",
            available = "iOS 18.0"
        )
    )]
    pub fn before_low_latency_ca_transaction_commit(main: MainThread) -> UiUpdateActionPhase {
        main.never()
    }
}

impl UiUpdateActionPhase {
    /// `UIKit.UIUpdateActionPhase.afterLowLatencyCATransactionCommit`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "afterLowLatencyCATransactionCommit",
            available = "iOS 18.0"
        )
    )]
    pub fn after_low_latency_ca_transaction_commit(main: MainThread) -> UiUpdateActionPhase {
        main.never()
    }

    /// `UIKit.UIUpdateActionPhase.afterUpdateComplete`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "afterUpdateComplete", available = "iOS 18.0")
    )]
    pub fn after_update_complete(main: MainThread) -> UiUpdateActionPhase {
        main.never()
    }
}
