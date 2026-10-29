// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any Foundation.PortDelegate`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "Foundation.PortDelegate"))]
pub struct AnyPortDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyPortDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyPortDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyPortDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyPortDelegate {
    /// An object that conforms to `Foundation.PortDelegate` by `value`'s impl of `PortDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: PortDelegate>(main: MainThread, value: T) -> AnyPortDelegate {
        let _ = value;
        main.never()
    }
}

/// `Foundation.PortDelegate`, which a type conforms to through an adapter: `AnyPortDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "Foundation.PortDelegate"))]
pub trait PortDelegate: Sized + 'static {}

/// `Foundation.PortMessage`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.PortMessage",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct PortMessage {
    pub(crate) absent: Absent,
}

impl Clone for PortMessage {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PortMessage {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.PortMessage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<PortMessage> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &PortMessage) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl PortMessage {
    /// `Foundation.PortMessage.init(send:receive:components:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(send:receive:components:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_send_receive_components(
        platform: Platform,
        send_port: Option<&Port>,
        reply_port: Option<&Port>,
        components: Option<&[&NsObject]>,
    ) -> PortMessage {
        let _ = (send_port, reply_port, components);
        platform.never()
    }

    /// `Foundation.PortMessage.receivePort`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "receivePort", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn receive_port(&self) -> Option<Port> {
        match self.absent {}
    }

    /// `Foundation.PortMessage.sendPort`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sendPort", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn send_port(&self) -> Option<Port> {
        match self.absent {}
    }

    /// `Foundation.PortMessage.send(before:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "send(before:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn send(&self, date: &Date) -> bool {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.PortMessage.msgid`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "msgid", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn msgid(&self) -> u32 {
        match self.absent {}
    }

    /// Sets `Foundation.PortMessage.msgid`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "msgid", set, available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn set_msgid(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.PortMessage.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> PortMessage {
        platform.never()
    }
}

/// `Foundation.POSIXError`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.POSIXError"))]
pub struct PosixError {
    pub(crate) absent: Absent,
}

impl Clone for PosixError {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PosixError {
    /// `Foundation.POSIXError.errorCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "errorCode"))]
    pub fn error_code(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.POSIXError.errorDomain`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "errorDomain"))]
    pub fn error_domain(platform: Platform) -> String {
        platform.never()
    }

    /// `Foundation.POSIXError.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.Predicate`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.Predicate"))]
pub struct Predicate<Input> {
    pub(crate) absent: Absent,
    input: PhantomData<Input>,
}

impl<Input> Clone for Predicate<Input> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.input;
        match self.absent {}
    }
}
