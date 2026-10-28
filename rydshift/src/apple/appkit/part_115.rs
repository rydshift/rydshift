// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDatePickerElementFlags {
    /// `AppKit.NSDatePicker.ElementFlags.hourMinute`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "hourMinute", main_actor)
    )]
    pub fn hour_minute(main: MainThread) -> NsDatePickerElementFlags {
        main.never()
    }

    /// `AppKit.NSDatePicker.ElementFlags.hourMinuteSecond`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "hourMinuteSecond", main_actor)
    )]
    pub fn hour_minute_second(main: MainThread) -> NsDatePickerElementFlags {
        main.never()
    }

    /// `AppKit.NSDatePicker.ElementFlags.timeZone`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "timeZone", main_actor)
    )]
    pub fn time_zone(main: MainThread) -> NsDatePickerElementFlags {
        main.never()
    }

    /// `AppKit.NSDatePicker.ElementFlags.yearMonth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "yearMonth", main_actor)
    )]
    pub fn year_month(main: MainThread) -> NsDatePickerElementFlags {
        main.never()
    }

    /// `AppKit.NSDatePicker.ElementFlags.yearMonthDay`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "yearMonthDay", main_actor)
    )]
    pub fn year_month_day(main: MainThread) -> NsDatePickerElementFlags {
        main.never()
    }

    /// `AppKit.NSDatePicker.ElementFlags.era`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "era", main_actor))]
    pub fn era(main: MainThread) -> NsDatePickerElementFlags {
        main.never()
    }
}

/// `AppKit.NSDatePicker.Mode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSDatePicker.Mode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsDatePickerMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "single"))]
    Single,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "range"))]
    Range,
}

/// `AppKit.NSDatePicker.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSDatePicker.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsDatePickerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "textFieldAndStepper"))]
    TextFieldAndStepper,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "clockAndCalendar"))]
    ClockAndCalendar,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "textField"))]
    TextField,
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
