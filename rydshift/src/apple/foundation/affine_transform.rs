// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.AffineTransform`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.AffineTransform", available = "macOS 15.0")
)]
pub struct AffineTransform {
    pub(crate) absent: Absent,
}

impl Clone for AffineTransform {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AffineTransform {
    /// `Foundation.AffineTransform.m11`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "m11", available = "macOS 15.0")
    )]
    pub fn m11(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `Foundation.AffineTransform.m11`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "m11", set, available = "macOS 15.0")
    )]
    pub fn set_m11(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.AffineTransform.m12`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "m12", available = "macOS 15.0")
    )]
    pub fn m12(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `Foundation.AffineTransform.m12`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "m12", set, available = "macOS 15.0")
    )]
    pub fn set_m12(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.AffineTransform.m21`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "m21", available = "macOS 15.0")
    )]
    pub fn m21(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `Foundation.AffineTransform.m21`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "m21", set, available = "macOS 15.0")
    )]
    pub fn set_m21(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.AffineTransform.m22`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "m22", available = "macOS 15.0")
    )]
    pub fn m22(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `Foundation.AffineTransform.m22`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "m22", set, available = "macOS 15.0")
    )]
    pub fn set_m22(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.AffineTransform.tX`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "tX", available = "macOS 15.0")
    )]
    pub fn t_x(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `Foundation.AffineTransform.tX`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "tX", set, available = "macOS 15.0")
    )]
    pub fn set_t_x(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl AffineTransform {
    /// `Foundation.AffineTransform.tY`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "tY", available = "macOS 15.0")
    )]
    pub fn t_y(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `Foundation.AffineTransform.tY`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "tY", set, available = "macOS 15.0")
    )]
    pub fn set_t_y(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.AffineTransform.init(m11:m12:m21:m22:tX:tY:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(m11:m12:m21:m22:tX:tY:)", available = "macOS 15.0")
    )]
    pub fn with_m11_m12_m21_m22_t_x_t_y(
        platform: Platform,
        m_11: f64,
        m_12: f64,
        m_21: f64,
        m_22: f64,
        t_x: f64,
        t_y: f64,
    ) -> AffineTransform {
        let _ = (m_11, m_12, m_21, m_22, t_x, t_y);
        platform.never()
    }

    /// `Foundation.AffineTransform.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> AffineTransform {
        platform.never()
    }

    /// `Foundation.AffineTransform.init(translationByX:byY:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(translationByX:byY:)", available = "macOS 15.0")
    )]
    pub fn with_translation_by_x_by_y(platform: Platform, x: f64, y: f64) -> AffineTransform {
        let _ = (x, y);
        platform.never()
    }

    /// `Foundation.AffineTransform.init(scaleByX:byY:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(scaleByX:byY:)", available = "macOS 15.0")
    )]
    pub fn with_scale_by_x_by_y(platform: Platform, x: f64, y: f64) -> AffineTransform {
        let _ = (x, y);
        platform.never()
    }

    /// `Foundation.AffineTransform.init(scale:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(scale:)", available = "macOS 15.0")
    )]
    pub fn with_scale(platform: Platform, factor: f64) -> AffineTransform {
        let _ = factor;
        platform.never()
    }

    /// `Foundation.AffineTransform.init(rotationByRadians:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rotationByRadians:)", available = "macOS 15.0")
    )]
    pub fn with_rotation_by_radians(platform: Platform, angle: f64) -> AffineTransform {
        let _ = angle;
        platform.never()
    }

    /// `Foundation.AffineTransform.init(rotationByDegrees:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rotationByDegrees:)", available = "macOS 15.0")
    )]
    pub fn with_rotation_by_degrees(platform: Platform, angle: f64) -> AffineTransform {
        let _ = angle;
        platform.never()
    }

    /// `Foundation.AffineTransform.identity`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "identity", available = "macOS 15.0")
    )]
    pub fn identity(platform: Platform) -> AffineTransform {
        platform.never()
    }
}
