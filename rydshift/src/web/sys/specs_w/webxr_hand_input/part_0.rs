// What `webxr-hand-input` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrFrame {
    /// `XRFrame.getJointPose`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.getJointPose`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getJointPose", throws))]
    pub fn get_joint_pose(
        &self,
        feature: crate::web::sys::features::XrFrameGetJointPose,
        joint: &XrJointSpace,
        base_space: &XrSpace,
    ) -> Result<Option<XrJointPose>, XrFrameGetJointPoseError> {
        let _ = (feature, joint, base_space);
        match self.absent {}
    }

    /// `XRFrame.fillJointRadii`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.fillJointRadii`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "fillJointRadii", throws))]
    pub fn fill_joint_radii(
        &self,
        feature: crate::web::sys::features::XrFrameFillJointRadii,
        joint_spaces: &[XrJointSpace],
        radii: &JsValue,
    ) -> Result<bool, XrFrameFillJointRadiiError> {
        let _ = (feature, joint_spaces, radii);
        match self.absent {}
    }

    /// `XRFrame.fillPoses`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRFrame.fillPoses`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "fillPoses", throws))]
    pub fn fill_poses(
        &self,
        feature: crate::web::sys::features::XrFrameFillPoses,
        spaces: &[XrSpace],
        base_space: &XrSpace,
        transforms: &JsValue,
    ) -> Result<bool, XrFrameFillPosesError> {
        let _ = (feature, spaces, base_space, transforms);
        match self.absent {}
    }
}

impl XrInputSource {
    /// `XRInputSource.hand`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRInputSource.hand`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hand"))]
    pub fn hand(&self, feature: crate::web::sys::features::XrInputSourceHand) -> Option<XrHand> {
        let _ = feature;
        match self.absent {}
    }
}

/// `XRHand`: [MDN](https://developer.mozilla.org/docs/Web/API/XRHand).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRHand`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRHand"))]
pub struct XrHand {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for XrHand {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrHand {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrHand {}

impl Handle for XrHand {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrHand {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRHand"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrHand {
    /// `XRHand.keys`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRHand.keys`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "keys"))]
    pub fn keys(&self) -> Vec<XrHandJoint> {
        match self.absent {}
    }

    /// `XRHand.values`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRHand.values`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "values"))]
    pub fn values(&self) -> Vec<XrJointSpace> {
        match self.absent {}
    }

    /// `XRHand.size`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRHand.size`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }

    /// `XRHand.get`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRHand.get`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "get"))]
    pub fn get(&self, key: XrHandJoint) -> XrJointSpace {
        let _ = key;
        match self.absent {}
    }
}

/// `XRJointSpace`: [MDN](https://developer.mozilla.org/docs/Web/API/XRJointSpace).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRJointSpace`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRJointSpace"))]
pub struct XrJointSpace {
    pub(in crate::web::sys) parent: XrSpace,
}

impl std::ops::Deref for XrJointSpace {
    type Target = XrSpace;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &XrSpace {
        &self.parent
    }
}

impl Clone for XrJointSpace {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrJointSpace {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrJointSpace {}

impl Handle for XrJointSpace {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrJointSpace {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRJointSpace"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrJointSpace {
    /// `XRJointSpace.jointName`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRJointSpace.jointName`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "jointName"))]
    pub fn joint_name(&self) -> XrHandJoint {
        match self.absent {}
    }
}
