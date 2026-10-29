// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl MeasurementFormatter {
    /// `Foundation.MeasurementFormatter.unitOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unitOptions"))]
    pub fn unit_options(&self) -> MeasurementFormatterUnitOptions {
        match self.absent {}
    }

    /// Sets `Foundation.MeasurementFormatter.unitOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unitOptions", set))]
    pub fn set_unit_options(&self, value: MeasurementFormatterUnitOptions) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.MeasurementFormatter.unitStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unitStyle"))]
    pub fn unit_style(&self) -> FormatterUnitStyle {
        match self.absent {}
    }

    /// Sets `Foundation.MeasurementFormatter.unitStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unitStyle", set))]
    pub fn set_unit_style(&self, value: FormatterUnitStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.MeasurementFormatter.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Option<Locale> {
        match self.absent {}
    }

    /// Sets `Foundation.MeasurementFormatter.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&self, value: Option<&Locale>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.MeasurementFormatter.numberFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberFormatter"))]
    pub fn number_formatter(&self) -> Option<NumberFormatter> {
        match self.absent {}
    }

    /// Sets `Foundation.MeasurementFormatter.numberFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberFormatter", set))]
    pub fn set_number_formatter(&self, value: Option<&NumberFormatter>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.MeasurementFormatter.string(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(from:)"))]
    pub fn string(&self, unit: &Unit) -> String {
        let _ = unit;
        match self.absent {}
    }

    /// `Foundation.MeasurementFormatter.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<MeasurementFormatter> {
        let _ = coder;
        platform.never()
    }
}

impl MeasurementFormatter {
    /// `Foundation.MeasurementFormatter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> MeasurementFormatter {
        platform.never()
    }

    /// `Foundation.MeasurementFormatter.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.MeasurementFormatter.UnitOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.MeasurementFormatter.UnitOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MeasurementFormatterUnitOptions(pub usize);

impl std::ops::BitOr for MeasurementFormatterUnitOptions {
    type Output = MeasurementFormatterUnitOptions;

    fn bitor(self, other: MeasurementFormatterUnitOptions) -> MeasurementFormatterUnitOptions {
        MeasurementFormatterUnitOptions(self.0 | other.0)
    }
}

impl MeasurementFormatterUnitOptions {
    /// `Foundation.MeasurementFormatter.UnitOptions.providedUnit`.
    pub const PROVIDED_UNIT: MeasurementFormatterUnitOptions = MeasurementFormatterUnitOptions(1);

    /// `Foundation.MeasurementFormatter.UnitOptions.naturalScale`.
    pub const NATURAL_SCALE: MeasurementFormatterUnitOptions = MeasurementFormatterUnitOptions(2);

    /// `Foundation.MeasurementFormatter.UnitOptions.temperatureWithoutUnit`.
    pub const TEMPERATURE_WITHOUT_UNIT: MeasurementFormatterUnitOptions =
        MeasurementFormatterUnitOptions(4);
}

/// `Foundation.Notification`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.Notification"))]
pub struct Notification {
    pub(crate) absent: Absent,
}

impl Clone for Notification {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Notification {
    /// `Foundation.Notification.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> NsNotificationName {
        match self.absent {}
    }

    /// Sets `Foundation.Notification.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name", set))]
    pub fn set_name(&mut self, value: &NsNotificationName) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Notification.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Notification.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Notification.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.NotificationCenter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NotificationCenter")
)]
pub struct NotificationCenter {
    pub(crate) absent: Absent,
}

impl Clone for NotificationCenter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NotificationCenter {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NotificationCenter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NotificationCenter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NotificationCenter) -> bool {
        let _ = other;
        match self.absent {}
    }
}
