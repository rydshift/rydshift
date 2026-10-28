// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSBezierPath.ElementType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSBezierPath.ElementType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsBezierPathElementType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "moveTo"))]
    MoveTo,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "lineTo"))]
    LineTo,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cubicCurveTo"))]
    CubicCurveTo,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "closePath"))]
    ClosePath,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "quadraticCurveTo"))]
    QuadraticCurveTo,
}

/// `AppKit.NSBezierPath.LineCapStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSBezierPath.LineCapStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsBezierPathLineCapStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "butt"))]
    Butt,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "round"))]
    Round,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "square"))]
    Square,
}

/// `AppKit.NSBezierPath.LineJoinStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSBezierPath.LineJoinStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsBezierPathLineJoinStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "miter"))]
    Miter,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "round"))]
    Round,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bevel"))]
    Bevel,
}

/// `AppKit.NSBezierPath.WindingRule`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSBezierPath.WindingRule")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsBezierPathWindingRule {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "nonZero"))]
    NonZero,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "evenOdd"))]
    EvenOdd,
}

/// `AppKit.NSBindingInfoKey`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSBindingInfoKey"))]
pub struct NsBindingInfoKey {
    pub(crate) absent: Absent,
}

impl Clone for NsBindingInfoKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsBindingInfoKey {
    /// `AppKit.NSBindingInfoKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsBindingInfoKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSBindingInfoKey.observedObject`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "observedObject"))]
    pub fn observed_object(platform: Platform) -> NsBindingInfoKey {
        platform.never()
    }

    /// `AppKit.NSBindingInfoKey.observedKeyPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "observedKeyPath"))]
    pub fn observed_key_path(platform: Platform) -> NsBindingInfoKey {
        platform.never()
    }

    /// `AppKit.NSBindingInfoKey.options`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "options"))]
    pub fn options(platform: Platform) -> NsBindingInfoKey {
        platform.never()
    }
}

/// `AppKit.NSBindingName`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSBindingName"))]
pub struct NsBindingName {
    pub(crate) absent: Absent,
}

impl Clone for NsBindingName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsBindingName {
    /// `AppKit.NSBindingName.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsBindingName {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSBindingName.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsBindingName {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSBindingName.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alignment"))]
    pub fn alignment(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.alternateImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alternateImage"))]
    pub fn alternate_image(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.alternateTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alternateTitle"))]
    pub fn alternate_title(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.animate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "animate"))]
    pub fn animate(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.animationDelay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "animationDelay"))]
    pub fn animation_delay(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.argument`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "argument"))]
    pub fn argument(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.attributedString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "attributedString"))]
    pub fn attributed_string(platform: Platform) -> NsBindingName {
        platform.never()
    }

    /// `AppKit.NSBindingName.contentArray`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "contentArray"))]
    pub fn content_array(platform: Platform) -> NsBindingName {
        platform.never()
    }
}
