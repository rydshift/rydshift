// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CgRect {
    /// `CoreFoundation.CGRect.isNull`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isNull", module = "CoreGraphics")
    )]
    pub fn is_null(&self, platform: Platform) -> bool {
        platform.never()
    }

    /// `CoreFoundation.CGRect.isInfinite`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isInfinite", module = "CoreGraphics")
    )]
    pub fn is_infinite(&self, platform: Platform) -> bool {
        platform.never()
    }

    /// `CoreFoundation.CGRect.insetBy(dx:dy:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insetBy(dx:dy:)", module = "CoreGraphics")
    )]
    pub fn inset_by(&self, platform: Platform, dx: f64, dy: f64) -> CgRect {
        let _ = (dx, dy);
        platform.never()
    }

    /// `CoreFoundation.CGRect.integral`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "integral", module = "CoreGraphics")
    )]
    pub fn integral(&self, platform: Platform) -> CgRect {
        platform.never()
    }

    /// `CoreFoundation.CGRect.union(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "union(_:)", module = "CoreGraphics")
    )]
    pub fn union_(&self, platform: Platform, r_2: CgRect) -> CgRect {
        let _ = r_2;
        platform.never()
    }

    /// `CoreFoundation.CGRect.intersection(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "intersection(_:)", module = "CoreGraphics")
    )]
    pub fn intersection(&self, platform: Platform, r_2: CgRect) -> CgRect {
        let _ = r_2;
        platform.never()
    }

    /// `CoreFoundation.CGRect.offsetBy(dx:dy:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "offsetBy(dx:dy:)", module = "CoreGraphics")
    )]
    pub fn offset_by(&self, platform: Platform, dx: f64, dy: f64) -> CgRect {
        let _ = (dx, dy);
        platform.never()
    }

    /// `CoreFoundation.CGRect.contains(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "contains(_:)", module = "CoreGraphics")
    )]
    pub fn contains_cg_point(&self, platform: Platform, point: CgPoint) -> bool {
        let _ = point;
        platform.never()
    }

    /// `CoreFoundation.CGRect.contains(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "contains(_:)", module = "CoreGraphics")
    )]
    pub fn contains_cg_rect(&self, platform: Platform, rect_2: CgRect) -> bool {
        let _ = rect_2;
        platform.never()
    }

    /// `CoreFoundation.CGRect.intersects(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "intersects(_:)", module = "CoreGraphics")
    )]
    pub fn intersects(&self, platform: Platform, rect_2: CgRect) -> bool {
        let _ = rect_2;
        platform.never()
    }
}

/// `CoreGraphics.CGRenderingBufferProvider`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "CoreGraphics.CGRenderingBufferProvider")
)]
pub struct CgRenderingBufferProvider {
    pub(crate) absent: Absent,
}

impl Clone for CgRenderingBufferProvider {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgRenderingBufferProvider {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CgRenderingBufferProvider) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `CoreGraphics.CGScreenUpdateMoveDelta`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(record = "CoreGraphics.CGScreenUpdateMoveDelta")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgScreenUpdateMoveDelta {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "dX"))]
    pub d_x: i32,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "dY"))]
    pub d_y: i32,
}

impl CgScreenUpdateMoveDelta {
    /// `CoreGraphics.CGScreenUpdateMoveDelta.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> CgScreenUpdateMoveDelta {
        platform.never()
    }

    /// `CoreGraphics.CGScreenUpdateMoveDelta.init(dX:dY:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(dX:dY:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_d_x_d_y(platform: Platform, d_x: i32, d_y: i32) -> CgScreenUpdateMoveDelta {
        let _ = (d_x, d_y);
        platform.never()
    }
}

/// `CoreGraphics.CGShading`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "CoreGraphics.CGShading"))]
pub struct CgShading {
    pub(crate) absent: Absent,
}

impl Clone for CgShading {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgShading {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CgShading) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl CgShading {
    /// `CoreGraphics.CGShading.init(axialSpace:start:end:function:extendStart:extendEnd:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(axialSpace:start:end:function:extendStart:extendEnd:)")
    )]
    pub fn with_axial_space_start_end_function_extend_start_extend_end(
        platform: Platform,
        space: &CgColorSpace,
        start: CgPoint,
        end: CgPoint,
        function: &CgFunction,
        extend_start: bool,
        extend_end: bool,
    ) -> Option<CgShading> {
        let _ = (space, start, end, function, extend_start, extend_end);
        platform.never()
    }

    /// `CoreGraphics.CGShading.contentHeadroom`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "contentHeadroom",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn content_headroom(&self, since: Since26_0) -> f32 {
        let _ = since;
        match self.absent {}
    }
}

/// `CoreFoundation.CGSize`.
#[cfg_attr(rydshift, rydshift_tool::apple(record = "CoreFoundation.CGSize"))]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CgSize {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "width"))]
    pub width: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "height"))]
    pub height: f64,
}
