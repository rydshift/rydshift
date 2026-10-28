// What `hid` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `HIDUnitSystem`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HidUnitSystem {
    #[cfg_attr(rydshift, rydshift::web(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift::web(value = "si-linear"))]
    SiLinear,
    #[cfg_attr(rydshift, rydshift::web(value = "si-rotation"))]
    SiRotation,
    #[cfg_attr(rydshift, rydshift::web(value = "english-linear"))]
    EnglishLinear,
    #[cfg_attr(rydshift, rydshift::web(value = "english-rotation"))]
    EnglishRotation,
    #[cfg_attr(rydshift, rydshift::web(value = "vendor-defined"))]
    VendorDefined,
    #[cfg_attr(rydshift, rydshift::web(value = "reserved"))]
    Reserved,
}

/// The dictionary `HIDDeviceFilter`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct HidDeviceFilter {
    #[cfg_attr(rydshift, rydshift::web(member = "vendorId"))]
    pub vendor_id: Option<u32>,
    #[cfg_attr(rydshift, rydshift::web(member = "productId"))]
    pub product_id: Option<u16>,
    #[cfg_attr(rydshift, rydshift::web(member = "usagePage"))]
    pub usage_page: Option<u16>,
    #[cfg_attr(rydshift, rydshift::web(member = "usage"))]
    pub usage: Option<u16>,
}
