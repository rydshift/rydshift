// What `hid` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HIDInputReportEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/HIDInputReportEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.HIDInputReportEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HIDInputReportEvent"))]
pub struct HidInputReportEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for HidInputReportEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for HidInputReportEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HidInputReportEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HidInputReportEvent {}

impl Handle for HidInputReportEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HidInputReportEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HIDInputReportEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HidInputReportEvent {
    /// `HIDInputReportEvent.device`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HIDInputReportEvent.device`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "device"))]
    pub fn device(&self) -> HidDevice {
        match self.absent {}
    }

    /// `HIDInputReportEvent.reportId`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HIDInputReportEvent.reportId`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "reportId"))]
    pub fn report_id(&self) -> u8 {
        match self.absent {}
    }

    /// `HIDInputReportEvent.data`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HIDInputReportEvent.data`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "data"))]
    pub fn data(&self) -> Vec<u8> {
        match self.absent {}
    }
}

impl Navigator {
    /// `Navigator.hid`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.hid`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hid"))]
    pub fn hid(&self, feature: crate::web::sys::features::NavigatorHid) -> Hid {
        let _ = feature;
        match self.absent {}
    }
}

impl WorkerNavigator {
    /// `WorkerNavigator.hid`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WorkerNavigator.hid`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hid"))]
    pub fn hid(&self, feature: crate::web::sys::features::WorkerNavigatorHid) -> Hid {
        let _ = feature;
        match self.absent {}
    }
}

/// The dictionary `HIDDeviceRequestOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct HidDeviceRequestOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "filters"))]
    pub filters: Vec<HidDeviceFilter>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "exclusionFilters"))]
    pub exclusion_filters: Option<Vec<HidDeviceFilter>>,
}

/// The dictionary `HIDCollectionInfo`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct HidCollectionInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "usagePage"))]
    pub usage_page: Option<u16>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "usage"))]
    pub usage: Option<u16>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "type"))]
    pub type_: Option<u8>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "inputReports"))]
    pub input_reports: Option<Vec<HidReportInfo>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "outputReports"))]
    pub output_reports: Option<Vec<HidReportInfo>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "featureReports"))]
    pub feature_reports: Option<Vec<HidReportInfo>>,
}

/// The dictionary `HIDConnectionEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct HidConnectionEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "device"))]
    pub device: HidDevice,
}

/// The dictionary `HIDReportInfo`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct HidReportInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "reportId"))]
    pub report_id: Option<u8>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "items"))]
    pub items: Option<Vec<HidReportItem>>,
}

/// The dictionary `HIDReportItem`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct HidReportItem {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "isAbsolute"))]
    pub is_absolute: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "isArray"))]
    pub is_array: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "isBufferedBytes"))]
    pub is_buffered_bytes: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "isConstant"))]
    pub is_constant: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "isLinear"))]
    pub is_linear: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "isRange"))]
    pub is_range: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "isVolatile"))]
    pub is_volatile: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "hasNull"))]
    pub has_null: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "hasPreferredState"))]
    pub has_preferred_state: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "wrap"))]
    pub wrap: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "usages"))]
    pub usages: Option<Vec<u32>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "usageMinimum"))]
    pub usage_minimum: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "usageMaximum"))]
    pub usage_maximum: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "reportSize"))]
    pub report_size: Option<u16>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "reportCount"))]
    pub report_count: Option<u16>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "unitExponent"))]
    pub unit_exponent: Option<i8>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "unitSystem"))]
    pub unit_system: Option<HidUnitSystem>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "unitFactorLengthExponent"))]
    pub unit_factor_length_exponent: Option<i8>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "unitFactorMassExponent"))]
    pub unit_factor_mass_exponent: Option<i8>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "unitFactorTimeExponent"))]
    pub unit_factor_time_exponent: Option<i8>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "unitFactorTemperatureExponent"))]
    pub unit_factor_temperature_exponent: Option<i8>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "unitFactorCurrentExponent"))]
    pub unit_factor_current_exponent: Option<i8>,
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(member = "unitFactorLuminousIntensityExponent")
    )]
    pub unit_factor_luminous_intensity_exponent: Option<i8>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "logicalMinimum"))]
    pub logical_minimum: Option<i32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "logicalMaximum"))]
    pub logical_maximum: Option<i32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "physicalMinimum"))]
    pub physical_minimum: Option<i32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "physicalMaximum"))]
    pub physical_maximum: Option<i32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "strings"))]
    pub strings: Option<Vec<String>>,
}
