// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UIFocusAnimationContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIFocusAnimationContext", main_actor)
)]
pub struct AnyUiFocusAnimationContext {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiFocusAnimationContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiFocusAnimationContext {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiFocusAnimationContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIFocusAnimationCoordinator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIFocusAnimationCoordinator", main_actor)
)]
pub struct UiFocusAnimationCoordinator {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiFocusAnimationCoordinator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiFocusAnimationCoordinator {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFocusAnimationCoordinator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFocusAnimationCoordinator> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFocusAnimationCoordinator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiFocusAnimationCoordinator {
    /// `UIKit.UIFocusAnimationCoordinator.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiFocusAnimationCoordinator {
        main.never()
    }
}

/// `UIKit.UIFocusDebugger`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIFocusDebugger", main_actor)
)]
pub struct UiFocusDebugger {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiFocusDebugger {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiFocusDebugger {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFocusDebugger`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFocusDebugger> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFocusDebugger) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiFocusDebugger {
    /// `UIKit.UIFocusDebugger.help()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "help()"))]
    pub fn help(main: MainThread) -> AnyUiFocusDebuggerOutput {
        main.never()
    }

    /// `UIKit.UIFocusDebugger.status()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "status()"))]
    pub fn status(main: MainThread) -> AnyUiFocusDebuggerOutput {
        main.never()
    }

    /// `UIKit.UIFocusDebugger.checkFocusability(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "checkFocusability(for:)")
    )]
    pub fn check_focusability(main: MainThread, item: &AnyUiFocusItem) -> AnyUiFocusDebuggerOutput {
        let _ = item;
        main.never()
    }

    /// `UIKit.UIFocusDebugger.simulateFocusUpdateRequest(from:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "simulateFocusUpdateRequest(from:)")
    )]
    pub fn simulate_focus_update_request(
        main: MainThread,
        environment: &AnyUiFocusEnvironment,
    ) -> AnyUiFocusDebuggerOutput {
        let _ = environment;
        main.never()
    }

    /// `UIKit.UIFocusDebugger.focusGroups(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "focusGroups(for:)"))]
    pub fn focus_groups(
        main: MainThread,
        environment: &AnyUiFocusEnvironment,
    ) -> AnyUiFocusDebuggerOutput {
        let _ = environment;
        main.never()
    }

    /// `UIKit.UIFocusDebugger.preferredFocusEnvironments(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "preferredFocusEnvironments(for:)")
    )]
    pub fn preferred_focus_environments(
        main: MainThread,
        environment: &AnyUiFocusEnvironment,
    ) -> AnyUiFocusDebuggerOutput {
        let _ = environment;
        main.never()
    }

    /// `UIKit.UIFocusDebugger.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiFocusDebugger {
        main.never()
    }
}

/// `any UIKit.UIFocusDebuggerOutput`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIFocusDebuggerOutput", main_actor)
)]
pub struct AnyUiFocusDebuggerOutput {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiFocusDebuggerOutput {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiFocusDebuggerOutput {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiFocusDebuggerOutput) -> bool {
        let _ = other;
        match self.absent {}
    }
}
