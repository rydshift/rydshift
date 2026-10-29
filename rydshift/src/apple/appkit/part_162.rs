// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDatePickerElementFlags {
    /// `AppKit.NSDatePicker.ElementFlags.hourMinute`.
    pub const HOUR_MINUTE: NsDatePickerElementFlags = NsDatePickerElementFlags(12);

    /// `AppKit.NSDatePicker.ElementFlags.hourMinuteSecond`.
    pub const HOUR_MINUTE_SECOND: NsDatePickerElementFlags = NsDatePickerElementFlags(14);

    /// `AppKit.NSDatePicker.ElementFlags.timeZone`.
    pub const TIME_ZONE: NsDatePickerElementFlags = NsDatePickerElementFlags(16);

    /// `AppKit.NSDatePicker.ElementFlags.yearMonth`.
    pub const YEAR_MONTH: NsDatePickerElementFlags = NsDatePickerElementFlags(192);

    /// `AppKit.NSDatePicker.ElementFlags.yearMonthDay`.
    pub const YEAR_MONTH_DAY: NsDatePickerElementFlags = NsDatePickerElementFlags(224);

    /// `AppKit.NSDatePicker.ElementFlags.era`.
    pub const ERA: NsDatePickerElementFlags = NsDatePickerElementFlags(256);
}

/// `AppKit.NSDatePicker.Mode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSDatePicker.Mode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsDatePickerMode(pub usize);

impl NsDatePickerMode {
    /// `AppKit.NSDatePicker.Mode.single`.
    pub const SINGLE: NsDatePickerMode = NsDatePickerMode(0);

    /// `AppKit.NSDatePicker.Mode.range`.
    pub const RANGE: NsDatePickerMode = NsDatePickerMode(1);
}

/// `AppKit.NSDatePicker.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSDatePicker.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsDatePickerStyle(pub usize);

impl NsDatePickerStyle {
    /// `AppKit.NSDatePicker.Style.textFieldAndStepper`.
    pub const TEXT_FIELD_AND_STEPPER: NsDatePickerStyle = NsDatePickerStyle(0);

    /// `AppKit.NSDatePicker.Style.clockAndCalendar`.
    pub const CLOCK_AND_CALENDAR: NsDatePickerStyle = NsDatePickerStyle(1);

    /// `AppKit.NSDatePicker.Style.textField`.
    pub const TEXT_FIELD: NsDatePickerStyle = NsDatePickerStyle(2);
}

/// `AppKit.NSDeviceDescriptionKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSDeviceDescriptionKey")
)]
pub struct NsDeviceDescriptionKey {
    pub(crate) absent: Absent,
}

impl Clone for NsDeviceDescriptionKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDeviceDescriptionKey {
    /// `AppKit.NSDeviceDescriptionKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsDeviceDescriptionKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSDeviceDescriptionKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsDeviceDescriptionKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSDeviceDescriptionKey.resolution`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "resolution"))]
    pub fn resolution(platform: Platform) -> NsDeviceDescriptionKey {
        platform.never()
    }

    /// `AppKit.NSDeviceDescriptionKey.colorSpaceName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "colorSpaceName"))]
    pub fn color_space_name(platform: Platform) -> NsDeviceDescriptionKey {
        platform.never()
    }

    /// `AppKit.NSDeviceDescriptionKey.bitsPerSample`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bitsPerSample"))]
    pub fn bits_per_sample(platform: Platform) -> NsDeviceDescriptionKey {
        platform.never()
    }

    /// `AppKit.NSDeviceDescriptionKey.isScreen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isScreen"))]
    pub fn is_screen(platform: Platform) -> NsDeviceDescriptionKey {
        platform.never()
    }

    /// `AppKit.NSDeviceDescriptionKey.isPrinter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isPrinter"))]
    pub fn is_printer(platform: Platform) -> NsDeviceDescriptionKey {
        platform.never()
    }

    /// `AppKit.NSDeviceDescriptionKey.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "size"))]
    pub fn size(platform: Platform) -> NsDeviceDescriptionKey {
        platform.never()
    }
}

/// `AppKit.NSDictionaryController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSDictionaryController")
)]
pub struct NsDictionaryController {
    pub(crate) absent: Absent,
}

impl Clone for NsDictionaryController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDictionaryController {
    /// The value as a `AppKit.NSArrayController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_array_controller(&self) -> NsArrayController {
        match self.absent {}
    }

    /// The value as a `AppKit.NSObjectController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object_controller(&self) -> NsObjectController {
        match self.absent {}
    }

    /// The value as a `AppKit.NSController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_controller(&self) -> NsController {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSDictionaryController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDictionaryController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDictionaryController) -> bool {
        let _ = other;
        match self.absent {}
    }
}
