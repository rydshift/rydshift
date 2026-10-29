// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl Port {
    /// `Foundation.Port.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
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

impl<Input> Predicate<Input> {
    /// `Foundation.Predicate.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Predicate.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `Foundation.ProcessInfo`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.ProcessInfo"))]
pub struct ProcessInfo {
    pub(crate) absent: Absent,
}

impl Clone for ProcessInfo {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ProcessInfo {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.ProcessInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<ProcessInfo> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &ProcessInfo) -> bool {
        let _ = other;
        match self.absent {}
    }
}
