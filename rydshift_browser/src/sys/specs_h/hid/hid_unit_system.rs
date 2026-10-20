// What `hid` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `HIDUnitSystem`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HidUnitSystem {
    #[cfg_attr(rydshift, rydshift::host(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift::host(value = "si-linear"))]
    SiLinear,
    #[cfg_attr(rydshift, rydshift::host(value = "si-rotation"))]
    SiRotation,
    #[cfg_attr(rydshift, rydshift::host(value = "english-linear"))]
    EnglishLinear,
    #[cfg_attr(rydshift, rydshift::host(value = "english-rotation"))]
    EnglishRotation,
    #[cfg_attr(rydshift, rydshift::host(value = "vendor-defined"))]
    VendorDefined,
    #[cfg_attr(rydshift, rydshift::host(value = "reserved"))]
    Reserved,
}

/// The dictionary `HIDDeviceFilter`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct HidDeviceFilter {
    #[cfg_attr(rydshift, rydshift::host(member = "vendorId"))]
    pub vendor_id: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "productId"))]
    pub product_id: Option<u16>,
    #[cfg_attr(rydshift, rydshift::host(member = "usagePage"))]
    pub usage_page: Option<u16>,
    #[cfg_attr(rydshift, rydshift::host(member = "usage"))]
    pub usage: Option<u16>,
}
