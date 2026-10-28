// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIApplication.State`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIApplication.State"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiApplicationState {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "active"))]
    Active,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "inactive"))]
    Inactive,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "background"))]
    Background,
}

/// `UIKit.UIAttachmentBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIAttachmentBehavior", main_actor)
)]
pub struct UiAttachmentBehavior {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiAttachmentBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiAttachmentBehavior {
    /// The value as a `UIKit.UIDynamicBehavior`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_dynamic_behavior(&self) -> UiDynamicBehavior {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIAttachmentBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiAttachmentBehavior> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiAttachmentBehavior) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiAttachmentBehavior {
    /// `UIKit.UIAttachmentBehavior.attachedBehaviorType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attachedBehaviorType"))]
    pub fn attached_behavior_type(&self) -> UiAttachmentBehaviorAttachmentType {
        match self.absent {}
    }

    /// `UIKit.UIAttachmentBehavior.anchorPoint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "anchorPoint"))]
    pub fn anchor_point(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `UIKit.UIAttachmentBehavior.anchorPoint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "anchorPoint", set))]
    pub fn set_anchor_point(&self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAttachmentBehavior.length`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length"))]
    pub fn length(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIAttachmentBehavior.length`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length", set))]
    pub fn set_length(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAttachmentBehavior.damping`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "damping"))]
    pub fn damping(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIAttachmentBehavior.damping`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "damping", set))]
    pub fn set_damping(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAttachmentBehavior.frequency`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frequency"))]
    pub fn frequency(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIAttachmentBehavior.frequency`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frequency", set))]
    pub fn set_frequency(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAttachmentBehavior.frictionTorque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frictionTorque"))]
    pub fn friction_torque(&self) -> f64 {
        match self.absent {}
    }
}

impl UiAttachmentBehavior {
    /// Sets `UIKit.UIAttachmentBehavior.frictionTorque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frictionTorque", set))]
    pub fn set_friction_torque(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAttachmentBehavior.attachmentRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attachmentRange"))]
    pub fn attachment_range(&self) -> UiFloatRange {
        match self.absent {}
    }

    /// Sets `UIKit.UIAttachmentBehavior.attachmentRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attachmentRange", set))]
    pub fn set_attachment_range(&self, value: &UiFloatRange) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIAttachmentBehavior.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiAttachmentBehavior {
        main.never()
    }
}

/// `UIKit.UIAttachmentBehavior.AttachmentType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIAttachmentBehavior.AttachmentType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiAttachmentBehaviorAttachmentType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "items"))]
    Items,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "anchor"))]
    Anchor,
}

/// `UIKit.UIBackgroundConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIBackgroundConfiguration")
)]
pub struct UiBackgroundConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for UiBackgroundConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
