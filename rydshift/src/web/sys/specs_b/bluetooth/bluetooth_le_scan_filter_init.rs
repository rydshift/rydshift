// What `bluetooth` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `BluetoothLEScanFilterInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct BluetoothLeScanFilterInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "services"))]
    pub services: Option<Vec<BluetoothServiceUuid>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "name"))]
    pub name: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "namePrefix"))]
    pub name_prefix: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "manufacturerData"))]
    pub manufacturer_data: Option<Vec<BluetoothManufacturerDataFilterInit>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "serviceData"))]
    pub service_data: Option<Vec<BluetoothServiceDataFilterInit>>,
}

/// The dictionary `BluetoothManufacturerDataFilterInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct BluetoothManufacturerDataFilterInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "dataPrefix"))]
    pub data_prefix: Option<Vec<u8>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "mask"))]
    pub mask: Option<Vec<u8>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "companyIdentifier"))]
    pub company_identifier: u16,
}

/// The dictionary `BluetoothServiceDataFilterInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct BluetoothServiceDataFilterInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "dataPrefix"))]
    pub data_prefix: Option<Vec<u8>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "mask"))]
    pub mask: Option<Vec<u8>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "service"))]
    pub service: BluetoothServiceUuid,
}
