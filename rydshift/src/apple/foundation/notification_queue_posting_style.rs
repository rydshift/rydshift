// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NotificationQueue.PostingStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NotificationQueue.PostingStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationQueuePostingStyle(pub usize);

impl NotificationQueuePostingStyle {
    /// `Foundation.NotificationQueue.PostingStyle.whenIdle`.
    pub const WHEN_IDLE: NotificationQueuePostingStyle = NotificationQueuePostingStyle(1);

    /// `Foundation.NotificationQueue.PostingStyle.asap`.
    pub const ASAP: NotificationQueuePostingStyle = NotificationQueuePostingStyle(2);

    /// `Foundation.NotificationQueue.PostingStyle.now`.
    pub const NOW: NotificationQueuePostingStyle = NotificationQueuePostingStyle(3);
}

/// `Foundation.NSAffineTransform`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSAffineTransform",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsAffineTransform {
    absent: Absent,
}

impl Clone for NsAffineTransform {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAffineTransform {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSAffineTransform`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsAffineTransform> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsAffineTransform) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsAffineTransform {
    /// `Foundation.NSAffineTransform.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsAffineTransform {
        platform.never()
    }

    /// `Foundation.NSAffineTransform.translateX(by:yBy:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "translateX(by:yBy:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn translate_x(&self, delta_x: f64, delta_y: f64) {
        let _ = (delta_x, delta_y);
        match self.absent {}
    }

    /// `Foundation.NSAffineTransform.rotate(byDegrees:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "rotate(byDegrees:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn rotate_by_degrees(&self, angle: f64) {
        let _ = angle;
        match self.absent {}
    }

    /// `Foundation.NSAffineTransform.rotate(byRadians:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "rotate(byRadians:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn rotate_by_radians(&self, angle: f64) {
        let _ = angle;
        match self.absent {}
    }

    /// `Foundation.NSAffineTransform.scale(by:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scale(by:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn scale(&self, scale: f64) {
        let _ = scale;
        match self.absent {}
    }

    /// `Foundation.NSAffineTransform.scaleX(by:yBy:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "scaleX(by:yBy:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn scale_x(&self, scale_x: f64, scale_y: f64) {
        let _ = (scale_x, scale_y);
        match self.absent {}
    }

    /// `Foundation.NSAffineTransform.invert()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invert()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn invert(&self) {
        match self.absent {}
    }

    /// `Foundation.NSAffineTransform.transform(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "transform(_:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn transform_cg_point(&self, a_point: CgPoint) -> CgPoint {
        let _ = a_point;
        match self.absent {}
    }

    /// `Foundation.NSAffineTransform.transform(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "transform(_:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn transform_cg_size(&self, a_size: CgSize) -> CgSize {
        let _ = a_size;
        match self.absent {}
    }

    /// `Foundation.NSAffineTransform.transformStruct`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "transformStruct",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn transform_struct(&self) -> NsAffineTransformStruct {
        match self.absent {}
    }
}

impl NsAffineTransform {
    /// Sets `Foundation.NSAffineTransform.transformStruct`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "transformStruct",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_transform_struct(&self, value: NsAffineTransformStruct) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSAffineTransform.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsAffineTransform> {
        let _ = coder;
        platform.never()
    }
}

/// `Foundation.NSAffineTransformStruct`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(record = "Foundation.NSAffineTransformStruct")
)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct NsAffineTransformStruct {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "m11"))]
    pub m_11: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "m12"))]
    pub m_12: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "m21"))]
    pub m_21: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "m22"))]
    pub m_22: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "tX"))]
    pub t_x: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "tY"))]
    pub t_y: f64,
}
