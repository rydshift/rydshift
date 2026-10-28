// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `Foundation.NSAffineTransform.encode(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encode(with:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSAffineTransform.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "supportsSecureCoding",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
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

impl NsAffineTransformStruct {
    /// `Foundation.NSAffineTransformStruct.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsAffineTransformStruct {
        platform.never()
    }

    /// `Foundation.NSAffineTransformStruct.init(m11:m12:m21:m22:tX:tY:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(m11:m12:m21:m22:tX:tY:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_m11_m12_m21_m22_t_x_t_y(
        platform: Platform,
        m_11: f64,
        m_12: f64,
        m_21: f64,
        m_22: f64,
        t_x: f64,
        t_y: f64,
    ) -> NsAffineTransformStruct {
        let _ = (m_11, m_12, m_21, m_22, t_x, t_y);
        platform.never()
    }
}
