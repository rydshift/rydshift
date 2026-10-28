// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl MassFormatter {
    /// `Foundation.MassFormatter.numberFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberFormatter"))]
    pub fn number_formatter(&self) -> Option<NumberFormatter> {
        match self.absent {}
    }

    /// Sets `Foundation.MassFormatter.numberFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberFormatter", set))]
    pub fn set_number_formatter(&self, value: Option<&NumberFormatter>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.MassFormatter.unitStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unitStyle"))]
    pub fn unit_style(&self) -> FormatterUnitStyle {
        match self.absent {}
    }

    /// Sets `Foundation.MassFormatter.unitStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unitStyle", set))]
    pub fn set_unit_style(&self, value: FormatterUnitStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.MassFormatter.isForPersonMassUse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isForPersonMassUse"))]
    pub fn is_for_person_mass_use(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.MassFormatter.isForPersonMassUse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isForPersonMassUse", set))]
    pub fn set_is_for_person_mass_use(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.MassFormatter.string(fromValue:unit:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(fromValue:unit:)"))]
    pub fn string_from_value_unit(&self, value: f64, unit: MassFormatterUnit) -> String {
        let _ = (value, unit);
        match self.absent {}
    }

    /// `Foundation.MassFormatter.string(fromKilograms:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(fromKilograms:)"))]
    pub fn string_from_kilograms(&self, number_in_kilograms: f64) -> String {
        let _ = number_in_kilograms;
        match self.absent {}
    }

    /// `Foundation.MassFormatter.unitString(fromValue:unit:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unitString(fromValue:unit:)"))]
    pub fn unit_string(&self, value: f64, unit: MassFormatterUnit) -> String {
        let _ = (value, unit);
        match self.absent {}
    }

    /// `Foundation.MassFormatter.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<MassFormatter> {
        let _ = coder;
        platform.never()
    }
}

impl MassFormatter {
    /// `Foundation.MassFormatter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> MassFormatter {
        platform.never()
    }
}

/// `Foundation.MassFormatter.Unit`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "Foundation.MassFormatter.Unit"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MassFormatterUnit(pub isize);

impl MassFormatterUnit {
    /// `Foundation.MassFormatter.Unit.gram`.
    pub const GRAM: MassFormatterUnit = MassFormatterUnit(11);

    /// `Foundation.MassFormatter.Unit.kilogram`.
    pub const KILOGRAM: MassFormatterUnit = MassFormatterUnit(14);

    /// `Foundation.MassFormatter.Unit.ounce`.
    pub const OUNCE: MassFormatterUnit = MassFormatterUnit(1537);

    /// `Foundation.MassFormatter.Unit.pound`.
    pub const POUND: MassFormatterUnit = MassFormatterUnit(1538);

    /// `Foundation.MassFormatter.Unit.stone`.
    pub const STONE: MassFormatterUnit = MassFormatterUnit(1539);
}

/// `Foundation.MeasurementFormatter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.MeasurementFormatter")
)]
pub struct MeasurementFormatter {
    pub(crate) absent: Absent,
}

impl Clone for MeasurementFormatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl MeasurementFormatter {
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

    /// The value, where `object` is a `Foundation.MeasurementFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<MeasurementFormatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &MeasurementFormatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
