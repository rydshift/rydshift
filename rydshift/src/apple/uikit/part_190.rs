// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl AnyUiFocusDebuggerOutput {
    /// An object that conforms to `UIKit.UIFocusDebuggerOutput` by `value`'s impl of `UiFocusDebuggerOutput`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiFocusDebuggerOutput>(main: MainThread, value: T) -> AnyUiFocusDebuggerOutput {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIFocusDebuggerOutput`, which a type conforms to through an adapter: `AnyUiFocusDebuggerOutput::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIFocusDebuggerOutput")
)]
pub trait UiFocusDebuggerOutput: Sized + 'static {}

/// `UIKit.UIFocusEffect`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIFocusEffect"))]
pub struct UiFocusEffect {
    pub(crate) absent: Absent,
}

impl Clone for UiFocusEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiFocusEffect {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFocusEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFocusEffect> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFocusEffect) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiFocusEffect {
    /// `UIKit.UIFocusEffect.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiFocusEffect {
        platform.never()
    }
}

/// `any UIKit.UIFocusEnvironment`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIFocusEnvironment", main_actor)
)]
pub struct AnyUiFocusEnvironment {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiFocusEnvironment {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiFocusEnvironment {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiFocusEnvironment) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIFocusGroupPriority`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIFocusGroupPriority")
)]
pub struct UiFocusGroupPriority {
    pub(crate) absent: Absent,
}

impl Clone for UiFocusGroupPriority {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
