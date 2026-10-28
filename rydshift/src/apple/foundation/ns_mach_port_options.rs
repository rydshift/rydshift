// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSMachPort.Options`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSMachPort.Options", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsMachPortOptions(pub usize);

impl NsMachPortOptions {
    /// `Foundation.NSMachPort.Options.deallocateSendRight`.
    pub const DEALLOCATE_SEND_RIGHT: NsMachPortOptions = NsMachPortOptions(1);

    /// `Foundation.NSMachPort.Options.deallocateReceiveRight`.
    pub const DEALLOCATE_RECEIVE_RIGHT: NsMachPortOptions = NsMachPortOptions(2);
}

impl std::ops::BitOr for NsMachPortOptions {
    type Output = NsMachPortOptions;

    fn bitor(self, other: NsMachPortOptions) -> NsMachPortOptions {
        NsMachPortOptions(self.0 | other.0)
    }
}

/// `Foundation.NSMapEnumerator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSMapEnumerator")
)]
pub struct NsMapEnumerator {
    absent: Absent,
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

/// `Foundation.NSMapTableKeyCallBacks`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSMapTableKeyCallBacks")
)]
pub struct NsMapTableKeyCallBacks {
    absent: Absent,
}

impl Clone for NsMapTableKeyCallBacks {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMapTableKeyCallBacks {
    /// `Foundation.NSMapTableKeyCallBacks.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMapTableKeyCallBacks {
        platform.never()
    }
}

/// `Foundation.NSMapTableValueCallBacks`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSMapTableValueCallBacks")
)]
pub struct NsMapTableValueCallBacks {
    absent: Absent,
}

impl Clone for NsMapTableValueCallBacks {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMapTableValueCallBacks {
    /// `Foundation.NSMapTableValueCallBacks.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMapTableValueCallBacks {
        platform.never()
    }
}

/// `Foundation.NSMeasurement`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSMeasurement"))]
pub struct NsMeasurement {
    absent: Absent,
}

impl Clone for NsMeasurement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMeasurement {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSMeasurement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMeasurement> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMeasurement) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsMeasurement {
    /// `Foundation.NSMeasurement.unit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unit"))]
    pub fn unit(&self) -> Unit {
        match self.absent {}
    }

    /// `Foundation.NSMeasurement.doubleValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "doubleValue"))]
    pub fn double_value(&self) -> f64 {
        match self.absent {}
    }

    /// `Foundation.NSMeasurement.init(doubleValue:unit:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(doubleValue:unit:)"))]
    pub fn with_double_value_unit(
        platform: Platform,
        double_value: f64,
        unit: &Unit,
    ) -> NsMeasurement {
        let _ = (double_value, unit);
        platform.never()
    }

    /// `Foundation.NSMeasurement.canBeConverted(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "canBeConverted(to:)"))]
    pub fn can_be_converted(&self, unit: &Unit) -> bool {
        let _ = unit;
        match self.absent {}
    }

    /// `Foundation.NSMeasurement.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsMeasurement> {
        let _ = coder;
        platform.never()
    }
}

/// `Foundation.NSMetadataItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSMetadataItem"))]
pub struct NsMetadataItem {
    absent: Absent,
}

impl Clone for NsMetadataItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMetadataItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSMetadataItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMetadataItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMetadataItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
