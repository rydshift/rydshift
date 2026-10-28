// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CgRect {
    /// `CoreFoundation.CGRect.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> CgRect {
        platform.never()
    }

    /// `CoreFoundation.CGRect.init(origin:size:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(origin:size:)"))]
    pub fn with_origin_size(platform: Platform, origin: CgPoint, size: CgSize) -> CgRect {
        let _ = (origin, size);
        platform.never()
    }

    /// `CoreFoundation.CGRect.zero`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "zero", module = "CoreGraphics")
    )]
    pub fn zero(platform: Platform) -> CgRect {
        platform.never()
    }

    /// `CoreFoundation.CGRect.init(x:y:width:height:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(x:y:width:height:)", module = "CoreGraphics")
    )]
    pub fn with_x_y_width_height_isize_isize_isize_isize(
        platform: Platform,
        x: isize,
        y: isize,
        width: isize,
        height: isize,
    ) -> CgRect {
        let _ = (x, y, width, height);
        platform.never()
    }

    /// `CoreFoundation.CGRect.debugDescription`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "debugDescription", module = "CoreGraphics")
    )]
    pub fn debug_description(&self, platform: Platform) -> String {
        platform.never()
    }

    /// `CoreFoundation.CGRect.hashValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hashValue", module = "CoreGraphics")
    )]
    pub fn hash_value(&self, platform: Platform) -> isize {
        platform.never()
    }

    /// `CoreFoundation.CGRect.applying(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "applying(_:)", module = "CoreGraphics")
    )]
    pub fn applying(&self, platform: Platform, t: CgAffineTransform) -> CgRect {
        let _ = t;
        platform.never()
    }

    /// `CoreFoundation.CGRect.null`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "null", module = "CoreGraphics")
    )]
    pub fn null(platform: Platform) -> CgRect {
        platform.never()
    }

    /// `CoreFoundation.CGRect.infinite`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "infinite", module = "CoreGraphics")
    )]
    pub fn infinite(platform: Platform) -> CgRect {
        platform.never()
    }

    /// `CoreFoundation.CGRect.minX`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minX", module = "CoreGraphics")
    )]
    pub fn min_x(&self, platform: Platform) -> f64 {
        platform.never()
    }
}

impl CgRect {
    /// `CoreFoundation.CGRect.midX`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "midX", module = "CoreGraphics")
    )]
    pub fn mid_x(&self, platform: Platform) -> f64 {
        platform.never()
    }

    /// `CoreFoundation.CGRect.maxX`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maxX", module = "CoreGraphics")
    )]
    pub fn max_x(&self, platform: Platform) -> f64 {
        platform.never()
    }

    /// `CoreFoundation.CGRect.minY`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minY", module = "CoreGraphics")
    )]
    pub fn min_y(&self, platform: Platform) -> f64 {
        platform.never()
    }

    /// `CoreFoundation.CGRect.midY`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "midY", module = "CoreGraphics")
    )]
    pub fn mid_y(&self, platform: Platform) -> f64 {
        platform.never()
    }

    /// `CoreFoundation.CGRect.maxY`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maxY", module = "CoreGraphics")
    )]
    pub fn max_y(&self, platform: Platform) -> f64 {
        platform.never()
    }

    /// `CoreFoundation.CGRect.width`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "width", module = "CoreGraphics")
    )]
    pub fn width(&self, platform: Platform) -> f64 {
        platform.never()
    }

    /// `CoreFoundation.CGRect.height`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "height", module = "CoreGraphics")
    )]
    pub fn height(&self, platform: Platform) -> f64 {
        platform.never()
    }

    /// `CoreFoundation.CGRect.equalTo(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "equalTo(_:)", module = "CoreGraphics")
    )]
    pub fn equal_to(&self, platform: Platform, rect_2: CgRect) -> bool {
        let _ = rect_2;
        platform.never()
    }

    /// `CoreFoundation.CGRect.standardized`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "standardized", module = "CoreGraphics")
    )]
    pub fn standardized(&self, platform: Platform) -> CgRect {
        platform.never()
    }

    /// `CoreFoundation.CGRect.isEmpty`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isEmpty", module = "CoreGraphics")
    )]
    pub fn is_empty(&self, platform: Platform) -> bool {
        platform.never()
    }
}
