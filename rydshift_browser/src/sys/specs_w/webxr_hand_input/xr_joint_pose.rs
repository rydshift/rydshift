// What `webxr-hand-input` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `XRJointPose`: [MDN](https://developer.mozilla.org/docs/Web/API/XRJointPose).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRJointPose`).
#[cfg_attr(rydshift, rydshift::host(interface = "XRJointPose"))]
pub struct XrJointPose {
    pub(in crate::sys) parent: XrPose,
}

impl std::ops::Deref for XrJointPose {
    type Target = XrPose;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &XrPose {
        &self.parent
    }
}

impl Clone for XrJointPose {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrJointPose {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrJointPose {}

impl Handle for XrJointPose {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrJointPose {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "XRJointPose"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrJointPose {
    /// `XRJointPose.radius`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRJointPose.radius`).
    #[cfg_attr(rydshift, rydshift::host(getter = "radius"))]
    pub fn radius(&self) -> f32 {
        match self.absent {}
    }
}

/// The enumeration `XRHandJoint`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum XrHandJoint {
    #[cfg_attr(rydshift, rydshift::host(value = "wrist"))]
    Wrist,
    #[cfg_attr(rydshift, rydshift::host(value = "thumb-metacarpal"))]
    ThumbMetacarpal,
    #[cfg_attr(rydshift, rydshift::host(value = "thumb-phalanx-proximal"))]
    ThumbPhalanxProximal,
    #[cfg_attr(rydshift, rydshift::host(value = "thumb-phalanx-distal"))]
    ThumbPhalanxDistal,
    #[cfg_attr(rydshift, rydshift::host(value = "thumb-tip"))]
    ThumbTip,
    #[cfg_attr(rydshift, rydshift::host(value = "index-finger-metacarpal"))]
    IndexFingerMetacarpal,
    #[cfg_attr(rydshift, rydshift::host(value = "index-finger-phalanx-proximal"))]
    IndexFingerPhalanxProximal,
    #[cfg_attr(rydshift, rydshift::host(value = "index-finger-phalanx-intermediate"))]
    IndexFingerPhalanxIntermediate,
    #[cfg_attr(rydshift, rydshift::host(value = "index-finger-phalanx-distal"))]
    IndexFingerPhalanxDistal,
    #[cfg_attr(rydshift, rydshift::host(value = "index-finger-tip"))]
    IndexFingerTip,
    #[cfg_attr(rydshift, rydshift::host(value = "middle-finger-metacarpal"))]
    MiddleFingerMetacarpal,
    #[cfg_attr(rydshift, rydshift::host(value = "middle-finger-phalanx-proximal"))]
    MiddleFingerPhalanxProximal,
    #[cfg_attr(rydshift, rydshift::host(value = "middle-finger-phalanx-intermediate"))]
    MiddleFingerPhalanxIntermediate,
    #[cfg_attr(rydshift, rydshift::host(value = "middle-finger-phalanx-distal"))]
    MiddleFingerPhalanxDistal,
    #[cfg_attr(rydshift, rydshift::host(value = "middle-finger-tip"))]
    MiddleFingerTip,
    #[cfg_attr(rydshift, rydshift::host(value = "ring-finger-metacarpal"))]
    RingFingerMetacarpal,
    #[cfg_attr(rydshift, rydshift::host(value = "ring-finger-phalanx-proximal"))]
    RingFingerPhalanxProximal,
    #[cfg_attr(rydshift, rydshift::host(value = "ring-finger-phalanx-intermediate"))]
    RingFingerPhalanxIntermediate,
    #[cfg_attr(rydshift, rydshift::host(value = "ring-finger-phalanx-distal"))]
    RingFingerPhalanxDistal,
    #[cfg_attr(rydshift, rydshift::host(value = "ring-finger-tip"))]
    RingFingerTip,
    #[cfg_attr(rydshift, rydshift::host(value = "pinky-finger-metacarpal"))]
    PinkyFingerMetacarpal,
    #[cfg_attr(rydshift, rydshift::host(value = "pinky-finger-phalanx-proximal"))]
    PinkyFingerPhalanxProximal,
    #[cfg_attr(rydshift, rydshift::host(value = "pinky-finger-phalanx-intermediate"))]
    PinkyFingerPhalanxIntermediate,
    #[cfg_attr(rydshift, rydshift::host(value = "pinky-finger-phalanx-distal"))]
    PinkyFingerPhalanxDistal,
    #[cfg_attr(rydshift, rydshift::host(value = "pinky-finger-tip"))]
    PinkyFingerTip,
}
