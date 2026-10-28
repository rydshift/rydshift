// What `usb` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl UsbConfiguration {
    /// `new USBConfiguration(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBConfiguration.USBConfiguration`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "USBConfiguration", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::UsbConfiguration,
        device: &UsbDevice,
        configuration_value: u8,
    ) -> Result<UsbConfiguration, UsbConfigurationConstructorError> {
        let _ = (feature, device, configuration_value);
        match scope.absent {}
    }

    /// `USBConfiguration.configurationValue`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBConfiguration.configurationValue`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "configurationValue"))]
    pub fn configuration_value(&self) -> u8 {
        match self.absent {}
    }

    /// `USBConfiguration.configurationName`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBConfiguration.configurationName`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "configurationName"))]
    pub fn configuration_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `USBConfiguration.interfaces`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBConfiguration.interfaces`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "interfaces"))]
    pub fn interfaces(&self) -> Vec<UsbInterface> {
        match self.absent {}
    }
}

/// `USBInterface`: [MDN](https://developer.mozilla.org/docs/Web/API/USBInterface).
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBInterface`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "USBInterface"))]
pub struct UsbInterface {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for UsbInterface {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for UsbInterface {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for UsbInterface {}

impl Handle for UsbInterface {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for UsbInterface {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "USBInterface"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl UsbInterface {
    /// `new USBInterface(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBInterface.USBInterface`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "USBInterface", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::UsbInterface,
        configuration: &UsbConfiguration,
        interface_number: u8,
    ) -> Result<UsbInterface, UsbInterfaceConstructorError> {
        let _ = (feature, configuration, interface_number);
        match scope.absent {}
    }

    /// `USBInterface.interfaceNumber`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBInterface.interfaceNumber`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "interfaceNumber"))]
    pub fn interface_number(&self) -> u8 {
        match self.absent {}
    }

    /// `USBInterface.alternate`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBInterface.alternate`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "alternate"))]
    pub fn alternate(&self) -> UsbAlternateInterface {
        match self.absent {}
    }

    /// `USBInterface.alternates`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBInterface.alternates`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "alternates"))]
    pub fn alternates(&self) -> Vec<UsbAlternateInterface> {
        match self.absent {}
    }

    /// `USBInterface.claimed`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.USBInterface.claimed`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "claimed"))]
    pub fn claimed(&self) -> bool {
        match self.absent {}
    }
}

/// `USBAlternateInterface`: [MDN](https://developer.mozilla.org/docs/Web/API/USBAlternateInterface).
/// Shipped by Blink, not by every engine (browser-compat-data `api.USBAlternateInterface`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "USBAlternateInterface"))]
pub struct UsbAlternateInterface {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for UsbAlternateInterface {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for UsbAlternateInterface {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for UsbAlternateInterface {}

impl Handle for UsbAlternateInterface {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for UsbAlternateInterface {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "USBAlternateInterface"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
