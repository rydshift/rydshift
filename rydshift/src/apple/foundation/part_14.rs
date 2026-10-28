// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl ByteCountFormatter {
    /// Sets `Foundation.ByteCountFormatter.includesUnit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "includesUnit", set))]
    pub fn set_includes_unit(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatter.includesCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "includesCount"))]
    pub fn includes_count(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.ByteCountFormatter.includesCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "includesCount", set))]
    pub fn set_includes_count(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatter.includesActualByteCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "includesActualByteCount"))]
    pub fn includes_actual_byte_count(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.ByteCountFormatter.includesActualByteCount`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "includesActualByteCount", set)
    )]
    pub fn set_includes_actual_byte_count(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatter.isAdaptive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAdaptive"))]
    pub fn is_adaptive(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.ByteCountFormatter.isAdaptive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAdaptive", set))]
    pub fn set_is_adaptive(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatter.zeroPadsFractionDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "zeroPadsFractionDigits"))]
    pub fn zero_pads_fraction_digits(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.ByteCountFormatter.zeroPadsFractionDigits`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "zeroPadsFractionDigits", set)
    )]
    pub fn set_zero_pads_fraction_digits(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatter.formattingContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formattingContext"))]
    pub fn formatting_context(&self) -> FormatterContext {
        match self.absent {}
    }
}

impl ByteCountFormatter {
    /// Sets `Foundation.ByteCountFormatter.formattingContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formattingContext", set))]
    pub fn set_formatting_context(&self, value: FormatterContext) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.ByteCountFormatter.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<ByteCountFormatter> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.ByteCountFormatter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> ByteCountFormatter {
        platform.never()
    }
}

/// `Foundation.ByteCountFormatter.CountStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.ByteCountFormatter.CountStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ByteCountFormatterCountStyle(pub isize);

impl ByteCountFormatterCountStyle {
    /// `Foundation.ByteCountFormatter.CountStyle.file`.
    pub const FILE: ByteCountFormatterCountStyle = ByteCountFormatterCountStyle(0);

    /// `Foundation.ByteCountFormatter.CountStyle.memory`.
    pub const MEMORY: ByteCountFormatterCountStyle = ByteCountFormatterCountStyle(1);

    /// `Foundation.ByteCountFormatter.CountStyle.decimal`.
    pub const DECIMAL: ByteCountFormatterCountStyle = ByteCountFormatterCountStyle(2);

    /// `Foundation.ByteCountFormatter.CountStyle.binary`.
    pub const BINARY: ByteCountFormatterCountStyle = ByteCountFormatterCountStyle(3);
}

/// `Foundation.ByteCountFormatter.Units`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.ByteCountFormatter.Units", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ByteCountFormatterUnits(pub usize);

impl std::ops::BitOr for ByteCountFormatterUnits {
    type Output = ByteCountFormatterUnits;

    fn bitor(self, other: ByteCountFormatterUnits) -> ByteCountFormatterUnits {
        ByteCountFormatterUnits(self.0 | other.0)
    }
}

impl ByteCountFormatterUnits {
    /// `Foundation.ByteCountFormatter.Units.useBytes`.
    pub const USE_BYTES: ByteCountFormatterUnits = ByteCountFormatterUnits(1);

    /// `Foundation.ByteCountFormatter.Units.useKB`.
    pub const USE_KB: ByteCountFormatterUnits = ByteCountFormatterUnits(2);

    /// `Foundation.ByteCountFormatter.Units.useMB`.
    pub const USE_MB: ByteCountFormatterUnits = ByteCountFormatterUnits(4);

    /// `Foundation.ByteCountFormatter.Units.useGB`.
    pub const USE_GB: ByteCountFormatterUnits = ByteCountFormatterUnits(8);

    /// `Foundation.ByteCountFormatter.Units.useTB`.
    pub const USE_TB: ByteCountFormatterUnits = ByteCountFormatterUnits(16);

    /// `Foundation.ByteCountFormatter.Units.usePB`.
    pub const USE_PB: ByteCountFormatterUnits = ByteCountFormatterUnits(32);

    /// `Foundation.ByteCountFormatter.Units.useEB`.
    pub const USE_EB: ByteCountFormatterUnits = ByteCountFormatterUnits(64);

    /// `Foundation.ByteCountFormatter.Units.useZB`.
    pub const USE_ZB: ByteCountFormatterUnits = ByteCountFormatterUnits(128);

    /// `Foundation.ByteCountFormatter.Units.useYBOrHigher`.
    pub const USE_YB_OR_HIGHER: ByteCountFormatterUnits = ByteCountFormatterUnits(65280);

    /// `Foundation.ByteCountFormatter.Units.useAll`.
    pub const USE_ALL: ByteCountFormatterUnits = ByteCountFormatterUnits(65535);
}

/// `Foundation.CachedURLResponse`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.CachedURLResponse"))]
pub struct CachedUrlResponse {
    pub(crate) absent: Absent,
}

impl Clone for CachedUrlResponse {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CachedUrlResponse {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.CachedURLResponse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<CachedUrlResponse> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CachedUrlResponse) -> bool {
        let _ = other;
        match self.absent {}
    }
}
