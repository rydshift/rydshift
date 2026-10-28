// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DistributedNotificationCenterCenterType {
    /// `Foundation.DistributedNotificationCenter.CenterType.init(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(_:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform, raw_value: &str) -> DistributedNotificationCenterCenterType {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.DistributedNotificationCenter.CenterType.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> DistributedNotificationCenterCenterType {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.DistributedNotificationCenter.CenterType.localNotificationCenterType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "localNotificationCenterType",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn local_notification_center_type(
        platform: Platform,
    ) -> DistributedNotificationCenterCenterType {
        platform.never()
    }
}

/// `Foundation.EnergyFormatter`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.EnergyFormatter"))]
pub struct EnergyFormatter {
    pub(crate) absent: Absent,
}

impl Clone for EnergyFormatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl EnergyFormatter {
    /// The value as a `Foundation.Formatter`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_formatter(&self) -> Formatter {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.EnergyFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<EnergyFormatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &EnergyFormatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl EnergyFormatter {
    /// `Foundation.EnergyFormatter.numberFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberFormatter"))]
    pub fn number_formatter(&self) -> Option<NumberFormatter> {
        match self.absent {}
    }

    /// Sets `Foundation.EnergyFormatter.numberFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberFormatter", set))]
    pub fn set_number_formatter(&self, value: Option<&NumberFormatter>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.EnergyFormatter.unitStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unitStyle"))]
    pub fn unit_style(&self) -> FormatterUnitStyle {
        match self.absent {}
    }

    /// Sets `Foundation.EnergyFormatter.unitStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unitStyle", set))]
    pub fn set_unit_style(&self, value: FormatterUnitStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.EnergyFormatter.isForFoodEnergyUse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isForFoodEnergyUse"))]
    pub fn is_for_food_energy_use(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.EnergyFormatter.isForFoodEnergyUse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isForFoodEnergyUse", set))]
    pub fn set_is_for_food_energy_use(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.EnergyFormatter.string(fromValue:unit:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(fromValue:unit:)"))]
    pub fn string_from_value_unit(&self, value: f64, unit: EnergyFormatterUnit) -> String {
        let _ = (value, unit);
        match self.absent {}
    }

    /// `Foundation.EnergyFormatter.string(fromJoules:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(fromJoules:)"))]
    pub fn string_from_joules(&self, number_in_joules: f64) -> String {
        let _ = number_in_joules;
        match self.absent {}
    }

    /// `Foundation.EnergyFormatter.unitString(fromValue:unit:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unitString(fromValue:unit:)"))]
    pub fn unit_string(&self, value: f64, unit: EnergyFormatterUnit) -> String {
        let _ = (value, unit);
        match self.absent {}
    }

    /// `Foundation.EnergyFormatter.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<EnergyFormatter> {
        let _ = coder;
        platform.never()
    }
}

impl EnergyFormatter {
    /// `Foundation.EnergyFormatter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> EnergyFormatter {
        platform.never()
    }
}

/// `Foundation.EnergyFormatter.Unit`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.EnergyFormatter.Unit")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct EnergyFormatterUnit(pub isize);

impl EnergyFormatterUnit {
    /// `Foundation.EnergyFormatter.Unit.joule`.
    pub const JOULE: EnergyFormatterUnit = EnergyFormatterUnit(11);

    /// `Foundation.EnergyFormatter.Unit.kilojoule`.
    pub const KILOJOULE: EnergyFormatterUnit = EnergyFormatterUnit(14);

    /// `Foundation.EnergyFormatter.Unit.calorie`.
    pub const CALORIE: EnergyFormatterUnit = EnergyFormatterUnit(1793);

    /// `Foundation.EnergyFormatter.Unit.kilocalorie`.
    pub const KILOCALORIE: EnergyFormatterUnit = EnergyFormatterUnit(1794);
}

/// `Foundation.ErrorUserInfoKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.ErrorUserInfoKey")
)]
pub struct ErrorUserInfoKey {
    pub(crate) absent: Absent,
}

impl Clone for ErrorUserInfoKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ErrorUserInfoKey {
    /// `Foundation.ErrorUserInfoKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> ErrorUserInfoKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.ErrorUserInfoKey.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.ErrorUserInfoKey.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue", set))]
    pub fn set_raw_value(&mut self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
