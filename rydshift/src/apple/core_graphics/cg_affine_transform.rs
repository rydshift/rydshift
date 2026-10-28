// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `CoreFoundation.CGAffineTransform`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(record = "CoreFoundation.CGAffineTransform")
)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CgAffineTransform {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "a"))]
    pub a: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "b"))]
    pub b: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "c"))]
    pub c: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "d"))]
    pub d: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "tx"))]
    pub tx: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "ty"))]
    pub ty: f64,
}

impl CgAffineTransform {
    /// `CoreFoundation.CGAffineTransform.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> CgAffineTransform {
        platform.never()
    }

    /// `CoreFoundation.CGAffineTransform.init(a:b:c:d:tx:ty:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(a:b:c:d:tx:ty:)"))]
    pub fn with_a_b_c_d_tx_ty(
        platform: Platform,
        a: f64,
        b: f64,
        c: f64,
        d: f64,
        tx: f64,
        ty: f64,
    ) -> CgAffineTransform {
        let _ = (a, b, c, d, tx, ty);
        platform.never()
    }

    /// `CoreFoundation.CGAffineTransform.identity`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "identity", module = "CoreGraphics")
    )]
    pub fn identity(platform: Platform) -> CgAffineTransform {
        platform.never()
    }

    /// `CoreFoundation.CGAffineTransform.hashValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hashValue", module = "CoreGraphics")
    )]
    pub fn hash_value(&self, platform: Platform) -> isize {
        platform.never()
    }

    /// `CoreFoundation.CGAffineTransform.init(translationX:y:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(translationX:y:)", module = "CoreGraphics")
    )]
    pub fn with_translation_x_y(platform: Platform, tx: f64, ty: f64) -> CgAffineTransform {
        let _ = (tx, ty);
        platform.never()
    }

    /// `CoreFoundation.CGAffineTransform.init(scaleX:y:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(scaleX:y:)", module = "CoreGraphics")
    )]
    pub fn with_scale_x_y(platform: Platform, sx: f64, sy: f64) -> CgAffineTransform {
        let _ = (sx, sy);
        platform.never()
    }

    /// `CoreFoundation.CGAffineTransform.init(rotationAngle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rotationAngle:)", module = "CoreGraphics")
    )]
    pub fn with_rotation_angle(platform: Platform, angle: f64) -> CgAffineTransform {
        let _ = angle;
        platform.never()
    }

    /// `CoreFoundation.CGAffineTransform.isIdentity`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isIdentity", module = "CoreGraphics")
    )]
    pub fn is_identity(&self, platform: Platform) -> bool {
        platform.never()
    }

    /// `CoreFoundation.CGAffineTransform.translatedBy(x:y:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "translatedBy(x:y:)", module = "CoreGraphics")
    )]
    pub fn translated_by(&self, platform: Platform, tx: f64, ty: f64) -> CgAffineTransform {
        let _ = (tx, ty);
        platform.never()
    }

    /// `CoreFoundation.CGAffineTransform.scaledBy(x:y:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scaledBy(x:y:)", module = "CoreGraphics")
    )]
    pub fn scaled_by(&self, platform: Platform, sx: f64, sy: f64) -> CgAffineTransform {
        let _ = (sx, sy);
        platform.never()
    }
}

impl CgAffineTransform {
    /// `CoreFoundation.CGAffineTransform.rotated(by:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rotated(by:)", module = "CoreGraphics")
    )]
    pub fn rotated(&self, platform: Platform, angle: f64) -> CgAffineTransform {
        let _ = angle;
        platform.never()
    }

    /// `CoreFoundation.CGAffineTransform.inverted()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "inverted()", module = "CoreGraphics")
    )]
    pub fn inverted(&self, platform: Platform) -> CgAffineTransform {
        platform.never()
    }

    /// `CoreFoundation.CGAffineTransform.concatenating(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "concatenating(_:)", module = "CoreGraphics")
    )]
    pub fn concatenating(&self, platform: Platform, t_2: CgAffineTransform) -> CgAffineTransform {
        let _ = t_2;
        platform.never()
    }

    /// `CoreFoundation.CGAffineTransform.init(_:_:_:_:_:_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(_:_:_:_:_:_:)", module = "CoreGraphics")
    )]
    pub fn new_f64_f64_f64_f64_f64_f64(
        platform: Platform,
        a: f64,
        b: f64,
        c: f64,
        d: f64,
        tx: f64,
        ty: f64,
    ) -> CgAffineTransform {
        let _ = (a, b, c, d, tx, ty);
        platform.never()
    }
}

/// `CoreGraphics.CGBitmapInfo`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "CoreGraphics.CGBitmapInfo", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgBitmapInfo(pub u32);

impl std::ops::BitOr for CgBitmapInfo {
    type Output = CgBitmapInfo;

    fn bitor(self, other: CgBitmapInfo) -> CgBitmapInfo {
        CgBitmapInfo(self.0 | other.0)
    }
}

/// `CoreGraphics.CGBitmapLayout`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "CoreGraphics.CGBitmapLayout"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CgBitmapLayout(pub u32);
