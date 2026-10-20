// What `input-device-capabilities` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl UiEvent {
    /// `UIEvent.sourceCapabilities`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.UIEvent.sourceCapabilities`).
    #[cfg_attr(rydshift, rydshift::host(getter = "sourceCapabilities"))]
    pub fn source_capabilities(
        &self,
        feature: crate::features::UiEventSourceCapabilities,
    ) -> Option<InputDeviceCapabilities> {
        let _ = feature;
        match self.absent {}
    }
}

/// `InputDeviceCapabilities`: [MDN](https://developer.mozilla.org/docs/Web/API/InputDeviceCapabilities).
/// Shipped by Blink, not by every engine (browser-compat-data `api.InputDeviceCapabilities`).
#[cfg_attr(rydshift, rydshift::host(interface = "InputDeviceCapabilities"))]
pub struct InputDeviceCapabilities {
    pub(in crate::sys) absent: Absent,
}

impl Clone for InputDeviceCapabilities {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for InputDeviceCapabilities {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for InputDeviceCapabilities {}

impl Handle for InputDeviceCapabilities {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for InputDeviceCapabilities {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "InputDeviceCapabilities"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl InputDeviceCapabilities {
    /// `new InputDeviceCapabilities(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.InputDeviceCapabilities.InputDeviceCapabilities`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "InputDeviceCapabilities"))]
    pub fn new(
        scope: &Window,
        feature: crate::features::InputDeviceCapabilities,
    ) -> InputDeviceCapabilities {
        let _ = feature;
        match scope.absent {}
    }

    /// `new InputDeviceCapabilities(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.InputDeviceCapabilities.InputDeviceCapabilities`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "InputDeviceCapabilities"))]
    pub fn new_with_device_init_dict(
        scope: &Window,
        feature: crate::features::InputDeviceCapabilities,
        device_init_dict: &InputDeviceCapabilitiesInit,
    ) -> InputDeviceCapabilities {
        let _ = (feature, device_init_dict);
        match scope.absent {}
    }

    /// `InputDeviceCapabilities.firesTouchEvents`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.InputDeviceCapabilities.firesTouchEvents`).
    #[cfg_attr(rydshift, rydshift::host(getter = "firesTouchEvents"))]
    pub fn fires_touch_events(&self) -> bool {
        match self.absent {}
    }
}

/// The dictionary `InputDeviceCapabilitiesInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct InputDeviceCapabilitiesInit {
    #[cfg_attr(rydshift, rydshift::host(member = "firesTouchEvents"))]
    pub fires_touch_events: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "pointerMovementScrolls"))]
    pub pointer_movement_scrolls: Option<bool>,
}
