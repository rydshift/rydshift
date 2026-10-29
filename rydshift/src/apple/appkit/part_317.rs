// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPopoverBehavior {
    /// `AppKit.NSPopover.Behavior.applicationDefined`.
    pub const APPLICATION_DEFINED: NsPopoverBehavior = NsPopoverBehavior(0);

    /// `AppKit.NSPopover.Behavior.transient`.
    pub const TRANSIENT: NsPopoverBehavior = NsPopoverBehavior(1);

    /// `AppKit.NSPopover.Behavior.semitransient`.
    pub const SEMITRANSIENT: NsPopoverBehavior = NsPopoverBehavior(2);
}

/// `AppKit.NSPopover.CloseReason`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSPopover.CloseReason")
)]
pub struct NsPopoverCloseReason {
    pub(crate) absent: Absent,
}

impl Clone for NsPopoverCloseReason {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPopoverCloseReason {
    /// `AppKit.NSPopover.CloseReason.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> NsPopoverCloseReason {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSPopover.CloseReason.standard`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "standard", main_actor)
    )]
    pub fn standard(main: MainThread) -> NsPopoverCloseReason {
        main.never()
    }

    /// `AppKit.NSPopover.CloseReason.detachToWindow`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "detachToWindow", main_actor)
    )]
    pub fn detach_to_window(main: MainThread) -> NsPopoverCloseReason {
        main.never()
    }
}

/// `any AppKit.NSPopoverDelegate`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSPopoverDelegate"))]
pub struct AnyNsPopoverDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsPopoverDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsPopoverDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsPopoverDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsPopoverDelegate {
    /// An object that conforms to `AppKit.NSPopoverDelegate` by `value`'s impl of `NsPopoverDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsPopoverDelegate>(main: MainThread, value: T) -> AnyNsPopoverDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSPopoverDelegate`, which a type conforms to through an adapter: `AnyNsPopoverDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSPopoverDelegate"))]
pub trait NsPopoverDelegate: Sized + 'static {
    /// `AppKit.NSPopoverDelegate.detachableWindow(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "detachableWindow(for:)"))]
    fn detachable_window(&self, main: MainThread, popover: NsPopover) -> Option<NsWindow> {
        let _ = popover;
        main.never()
    }

    /// `AppKit.NSPopoverDelegate.popoverDidClose(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "popoverDidClose(_:)"))]
    fn popover_did_close(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSPopoverDelegate.popoverDidDetach(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "popoverDidDetach(_:)"))]
    fn popover_did_detach(&self, main: MainThread, popover: NsPopover) {
        let _ = popover;
        main.never()
    }

    /// `AppKit.NSPopoverDelegate.popoverDidShow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "popoverDidShow(_:)"))]
    fn popover_did_show(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSPopoverDelegate.popoverShouldClose(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "popoverShouldClose(_:)"))]
    fn popover_should_close(&self, main: MainThread, popover: NsPopover) -> bool {
        let _ = popover;
        main.never()
    }

    /// `AppKit.NSPopoverDelegate.popoverShouldDetach(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "popoverShouldDetach(_:)")
    )]
    fn popover_should_detach(&self, main: MainThread, popover: NsPopover) -> bool {
        let _ = popover;
        main.never()
    }

    /// `AppKit.NSPopoverDelegate.popoverWillClose(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "popoverWillClose(_:)"))]
    fn popover_will_close(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSPopoverDelegate.popoverWillShow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "popoverWillShow(_:)"))]
    fn popover_will_show(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }
}

/// `AppKit.NSPopoverTouchBarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSPopoverTouchBarItem", main_actor)
)]
pub struct NsPopoverTouchBarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsPopoverTouchBarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsPopoverTouchBarItem {
    /// The value as a `AppKit.NSTouchBarItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_touch_bar_item(&self) -> NsTouchBarItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPopoverTouchBarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPopoverTouchBarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPopoverTouchBarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
