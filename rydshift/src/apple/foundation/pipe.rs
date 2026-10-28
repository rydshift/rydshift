// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.Pipe`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.Pipe"))]
pub struct Pipe {
    pub(crate) absent: Absent,
}

impl Clone for Pipe {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Pipe {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.Pipe`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<Pipe> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &Pipe) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Pipe {
    /// `Foundation.Pipe.fileHandleForReading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileHandleForReading"))]
    pub fn file_handle_for_reading(&self) -> FileHandle {
        match self.absent {}
    }

    /// `Foundation.Pipe.fileHandleForWriting`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileHandleForWriting"))]
    pub fn file_handle_for_writing(&self) -> FileHandle {
        match self.absent {}
    }

    /// `Foundation.Pipe.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Pipe {
        platform.never()
    }
}

/// `Foundation.Port`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.Port"))]
pub struct Port {
    pub(crate) absent: Absent,
}

impl Clone for Port {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Port {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.Port`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<Port> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &Port) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Port {
    /// `Foundation.Port.invalidate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidate()"))]
    pub fn invalidate(&self) {
        match self.absent {}
    }

    /// `Foundation.Port.isValid`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isValid"))]
    pub fn is_valid(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Port.schedule(in:forMode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "schedule(in:forMode:)"))]
    pub fn schedule(&self, run_loop: &RunLoop, mode: &RunLoopMode) {
        let _ = (run_loop, mode);
        match self.absent {}
    }

    /// `Foundation.Port.remove(from:forMode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(from:forMode:)"))]
    pub fn remove(&self, run_loop: &RunLoop, mode: &RunLoopMode) {
        let _ = (run_loop, mode);
        match self.absent {}
    }

    /// `Foundation.Port.reservedSpaceLength`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "reservedSpaceLength"))]
    pub fn reserved_space_length(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Port.send(before:components:from:reserved:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "send(before:components:from:reserved:)")
    )]
    pub fn send_before_components_from_reserved(
        &self,
        limit_date: &Date,
        components: Option<&NsMutableArray>,
        receive_port: Option<&Port>,
        header_space_reserved: isize,
    ) -> bool {
        let _ = (limit_date, components, receive_port, header_space_reserved);
        match self.absent {}
    }

    /// `Foundation.Port.send(before:msgid:components:from:reserved:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "send(before:msgid:components:from:reserved:)")
    )]
    pub fn send_before_msgid_components_from_reserved(
        &self,
        limit_date: &Date,
        msg_id: isize,
        components: Option<&NsMutableArray>,
        receive_port: Option<&Port>,
        header_space_reserved: isize,
    ) -> bool {
        let _ = (
            limit_date,
            msg_id,
            components,
            receive_port,
            header_space_reserved,
        );
        match self.absent {}
    }

    /// `Foundation.Port.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<Port> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.Port.didBecomeInvalidNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didBecomeInvalidNotification")
    )]
    pub fn did_become_invalid_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `Foundation.Port.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Port {
        platform.never()
    }
}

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
