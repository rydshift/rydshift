// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSMachPort`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSMachPort"))]
pub struct NsMachPort {
    pub(crate) absent: Absent,
}

impl Clone for NsMachPort {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMachPort {
    /// The value as a `Foundation.Port`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_port(&self) -> Port {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSMachPort`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMachPort> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMachPort) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsMachPort {
    /// `Foundation.NSMachPort.port(withMachPort:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "port(withMachPort:)"))]
    pub fn port_with_mach_port(platform: Platform, mach_port: u32) -> Port {
        let _ = mach_port;
        platform.never()
    }

    /// `Foundation.NSMachPort.init(machPort:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(machPort:)"))]
    pub fn with_mach_port(platform: Platform, mach_port: u32) -> NsMachPort {
        let _ = mach_port;
        platform.never()
    }

    /// `Foundation.NSMachPort.setDelegate(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setDelegate(_:)"))]
    pub fn set_delegate(&self, an_object: Option<&AnyNsMachPortDelegate>) {
        let _ = an_object;
        match self.absent {}
    }

    /// `Foundation.NSMachPort.delegate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "delegate()"))]
    pub fn delegate(&self) -> Option<AnyNsMachPortDelegate> {
        match self.absent {}
    }

    /// `Foundation.NSMachPort.port(withMachPort:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "port(withMachPort:options:)")
    )]
    pub fn port_with_mach_port_options(
        platform: Platform,
        mach_port: u32,
        f: NsMachPortOptions,
    ) -> Port {
        let _ = (mach_port, f);
        platform.never()
    }

    /// `Foundation.NSMachPort.init(machPort:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(machPort:options:)"))]
    pub fn with_mach_port_options(
        platform: Platform,
        mach_port: u32,
        f: NsMachPortOptions,
    ) -> NsMachPort {
        let _ = (mach_port, f);
        platform.never()
    }

    /// `Foundation.NSMachPort.machPort`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "machPort"))]
    pub fn mach_port(&self) -> u32 {
        match self.absent {}
    }

    /// `Foundation.NSMachPort.schedule(in:forMode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "schedule(in:forMode:)"))]
    pub fn schedule(&self, run_loop: &RunLoop, mode: &RunLoopMode) {
        let _ = (run_loop, mode);
        match self.absent {}
    }

    /// `Foundation.NSMachPort.remove(from:forMode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(from:forMode:)"))]
    pub fn remove(&self, run_loop: &RunLoop, mode: &RunLoopMode) {
        let _ = (run_loop, mode);
        match self.absent {}
    }

    /// `Foundation.NSMachPort.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsMachPort> {
        let _ = coder;
        platform.never()
    }
}

impl NsMachPort {
    /// `Foundation.NSMachPort.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMachPort {
        platform.never()
    }
}

/// `any Foundation.NSMachPortDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.NSMachPortDelegate")
)]
pub struct AnyNsMachPortDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsMachPortDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsMachPortDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsMachPortDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsMachPortDelegate {
    /// An object that conforms to `Foundation.NSMachPortDelegate` by `value`'s impl of `NsMachPortDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsMachPortDelegate>(main: MainThread, value: T) -> AnyNsMachPortDelegate {
        let _ = value;
        main.never()
    }
}

/// `Foundation.NSMachPortDelegate`, which a type conforms to through an adapter: `AnyNsMachPortDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "Foundation.NSMachPortDelegate")
)]
pub trait NsMachPortDelegate: Sized + 'static {}

/// `Foundation.NSMachPort.Options`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSMachPort.Options", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsMachPortOptions(pub usize);

impl std::ops::BitOr for NsMachPortOptions {
    type Output = NsMachPortOptions;

    fn bitor(self, other: NsMachPortOptions) -> NsMachPortOptions {
        NsMachPortOptions(self.0 | other.0)
    }
}

impl NsMachPortOptions {
    /// `Foundation.NSMachPort.Options.deallocateSendRight`.
    pub const DEALLOCATE_SEND_RIGHT: NsMachPortOptions = NsMachPortOptions(1);

    /// `Foundation.NSMachPort.Options.deallocateReceiveRight`.
    pub const DEALLOCATE_RECEIVE_RIGHT: NsMachPortOptions = NsMachPortOptions(2);
}

/// `Foundation.NSMapEnumerator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSMapEnumerator")
)]
pub struct NsMapEnumerator {
    pub(crate) absent: Absent,
}

impl Clone for NsMapEnumerator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMapEnumerator {
    /// `Foundation.NSMapEnumerator.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMapEnumerator {
        platform.never()
    }
}
