// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NumberFormatter.Style`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NumberFormatter.Style")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NumberFormatterStyle(pub usize);

impl NumberFormatterStyle {
    /// `Foundation.NumberFormatter.Style.none`.
    pub const NONE: NumberFormatterStyle = NumberFormatterStyle(0);

    /// `Foundation.NumberFormatter.Style.decimal`.
    pub const DECIMAL: NumberFormatterStyle = NumberFormatterStyle(1);

    /// `Foundation.NumberFormatter.Style.currency`.
    pub const CURRENCY: NumberFormatterStyle = NumberFormatterStyle(2);

    /// `Foundation.NumberFormatter.Style.percent`.
    pub const PERCENT: NumberFormatterStyle = NumberFormatterStyle(3);

    /// `Foundation.NumberFormatter.Style.scientific`.
    pub const SCIENTIFIC: NumberFormatterStyle = NumberFormatterStyle(4);

    /// `Foundation.NumberFormatter.Style.spellOut`.
    pub const SPELL_OUT: NumberFormatterStyle = NumberFormatterStyle(5);

    /// `Foundation.NumberFormatter.Style.ordinal`.
    pub const ORDINAL: NumberFormatterStyle = NumberFormatterStyle(6);

    /// `Foundation.NumberFormatter.Style.currencyISOCode`.
    pub const CURRENCY_ISO_CODE: NumberFormatterStyle = NumberFormatterStyle(8);

    /// `Foundation.NumberFormatter.Style.currencyPlural`.
    pub const CURRENCY_PLURAL: NumberFormatterStyle = NumberFormatterStyle(9);

    /// `Foundation.NumberFormatter.Style.currencyAccounting`.
    pub const CURRENCY_ACCOUNTING: NumberFormatterStyle = NumberFormatterStyle(10);
}

/// `Foundation.OperatingSystemVersion`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(record = "Foundation.OperatingSystemVersion")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OperatingSystemVersion {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "majorVersion"))]
    pub major_version: isize,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "minorVersion"))]
    pub minor_version: isize,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "patchVersion"))]
    pub patch_version: isize,
}

impl OperatingSystemVersion {
    /// `Foundation.OperatingSystemVersion.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> OperatingSystemVersion {
        platform.never()
    }

    /// `Foundation.OperatingSystemVersion.init(majorVersion:minorVersion:patchVersion:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(majorVersion:minorVersion:patchVersion:)")
    )]
    pub fn with_major_version_minor_version_patch_version(
        platform: Platform,
        major_version: isize,
        minor_version: isize,
        patch_version: isize,
    ) -> OperatingSystemVersion {
        let _ = (major_version, minor_version, patch_version);
        platform.never()
    }
}

/// `Foundation.Operation`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.Operation"))]
pub struct Operation {
    pub(crate) absent: Absent,
}

impl Clone for Operation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Operation {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.Operation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<Operation> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &Operation) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Operation {
    /// `Foundation.Operation.start()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "start()"))]
    pub fn start(&self) {
        match self.absent {}
    }

    /// `Foundation.Operation.main()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "main()"))]
    pub fn main(&self) {
        match self.absent {}
    }

    /// `Foundation.Operation.isCancelled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isCancelled"))]
    pub fn is_cancelled(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Operation.cancel()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cancel()"))]
    pub fn cancel(&self) {
        match self.absent {}
    }

    /// `Foundation.Operation.isExecuting`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isExecuting"))]
    pub fn is_executing(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Operation.isFinished`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFinished"))]
    pub fn is_finished(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Operation.isConcurrent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isConcurrent"))]
    pub fn is_concurrent(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Operation.isAsynchronous`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAsynchronous"))]
    pub fn is_asynchronous(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Operation.isReady`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isReady"))]
    pub fn is_ready(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.Operation.addDependency(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addDependency(_:)"))]
    pub fn add_dependency(&self, op: &Operation) {
        let _ = op;
        match self.absent {}
    }
}

impl Operation {
    /// `Foundation.Operation.removeDependency(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeDependency(_:)"))]
    pub fn remove_dependency(&self, op: &Operation) {
        let _ = op;
        match self.absent {}
    }

    /// `Foundation.Operation.dependencies`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dependencies"))]
    pub fn dependencies(&self) -> Vec<Operation> {
        match self.absent {}
    }

    /// `Foundation.Operation.waitUntilFinished()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "waitUntilFinished()"))]
    pub fn wait_until_finished(&self) {
        match self.absent {}
    }

    /// `Foundation.Operation.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.Operation.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name", set))]
    pub fn set_name(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Operation.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Operation {
        platform.never()
    }
}
