// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `AudioListener`: [MDN](https://developer.mozilla.org/docs/Web/API/AudioListener).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "AudioListener"))]
pub struct AudioListener {
    pub(in crate::sys) absent: Absent,
}

impl Clone for AudioListener {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AudioListener {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AudioListener {}

impl Handle for AudioListener {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AudioListener {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "AudioListener"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AudioListener {
    /// `AudioListener.positionX`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.positionX`).
    #[cfg_attr(rydshift, rydshift::host(getter = "positionX"))]
    pub fn position_x(&self, feature: crate::features::AudioListenerPositionX) -> AudioParam {
        let _ = feature;
        match self.absent {}
    }

    /// `AudioListener.positionY`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.positionY`).
    #[cfg_attr(rydshift, rydshift::host(getter = "positionY"))]
    pub fn position_y(&self, feature: crate::features::AudioListenerPositionY) -> AudioParam {
        let _ = feature;
        match self.absent {}
    }

    /// `AudioListener.positionZ`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.positionZ`).
    #[cfg_attr(rydshift, rydshift::host(getter = "positionZ"))]
    pub fn position_z(&self, feature: crate::features::AudioListenerPositionZ) -> AudioParam {
        let _ = feature;
        match self.absent {}
    }

    /// `AudioListener.forwardX`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.forwardX`).
    #[cfg_attr(rydshift, rydshift::host(getter = "forwardX"))]
    pub fn forward_x(&self, feature: crate::features::AudioListenerForwardX) -> AudioParam {
        let _ = feature;
        match self.absent {}
    }

    /// `AudioListener.forwardY`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.forwardY`).
    #[cfg_attr(rydshift, rydshift::host(getter = "forwardY"))]
    pub fn forward_y(&self, feature: crate::features::AudioListenerForwardY) -> AudioParam {
        let _ = feature;
        match self.absent {}
    }

    /// `AudioListener.forwardZ`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.forwardZ`).
    #[cfg_attr(rydshift, rydshift::host(getter = "forwardZ"))]
    pub fn forward_z(&self, feature: crate::features::AudioListenerForwardZ) -> AudioParam {
        let _ = feature;
        match self.absent {}
    }

    /// `AudioListener.upX`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.upX`).
    #[cfg_attr(rydshift, rydshift::host(getter = "upX"))]
    pub fn up_x(&self, feature: crate::features::AudioListenerUpX) -> AudioParam {
        let _ = feature;
        match self.absent {}
    }

    /// `AudioListener.upY`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.upY`).
    #[cfg_attr(rydshift, rydshift::host(getter = "upY"))]
    pub fn up_y(&self, feature: crate::features::AudioListenerUpY) -> AudioParam {
        let _ = feature;
        match self.absent {}
    }

    /// `AudioListener.upZ`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AudioListener.upZ`).
    #[cfg_attr(rydshift, rydshift::host(getter = "upZ"))]
    pub fn up_z(&self, feature: crate::features::AudioListenerUpZ) -> AudioParam {
        let _ = feature;
        match self.absent {}
    }

    /// `AudioListener.setPosition`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioListener.setPosition`).
    #[cfg_attr(rydshift, rydshift::host(method = "setPosition"))]
    pub fn set_position(&self, x: f32, y: f32, z: f32) {
        let _ = (x, y, z);
        match self.absent {}
    }
}

impl AudioListener {
    /// `AudioListener.setOrientation`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioListener.setOrientation`).
    #[cfg_attr(rydshift, rydshift::host(method = "setOrientation"))]
    pub fn set_orientation(&self, x: f32, y: f32, z: f32, x_up: f32, y_up: f32, z_up: f32) {
        let _ = (x, y, z, x_up, y_up, z_up);
        match self.absent {}
    }
}
