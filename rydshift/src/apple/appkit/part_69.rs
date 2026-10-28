// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsBezierPath {
    /// `AppKit.NSBezierPath.appendArc(withCenter:radius:startAngle:endAngle:clockwise:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "appendArc(withCenter:radius:startAngle:endAngle:clockwise:)"
        )
    )]
    pub fn append_arc_with_center_radius_start_angle_end_angle_clockwise(
        &self,
        center: CgPoint,
        radius: f64,
        start_angle: f64,
        end_angle: f64,
        clockwise: bool,
    ) {
        let _ = (center, radius, start_angle, end_angle, clockwise);
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.appendArc(withCenter:radius:startAngle:endAngle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendArc(withCenter:radius:startAngle:endAngle:)")
    )]
    pub fn append_arc_with_center_radius_start_angle_end_angle(
        &self,
        center: CgPoint,
        radius: f64,
        start_angle: f64,
        end_angle: f64,
    ) {
        let _ = (center, radius, start_angle, end_angle);
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.appendArc(from:to:radius:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendArc(from:to:radius:)"))]
    pub fn append_arc_from_to_radius(&self, point_1: CgPoint, point_2: CgPoint, radius: f64) {
        let _ = (point_1, point_2, radius);
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.append(withCGGlyph:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "append(withCGGlyph:in:)"))]
    pub fn append_with_cg_glyph_in(&self, glyph: u16, font: &NsFont) {
        let _ = (glyph, font);
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.appendRoundedRect(_:xRadius:yRadius:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendRoundedRect(_:xRadius:yRadius:)")
    )]
    pub fn append_rounded_rect(&self, rect: CgRect, x_radius: f64, y_radius: f64) {
        let _ = (rect, x_radius, y_radius);
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, point: CgPoint) -> bool {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsBezierPath> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSBezierPath.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsBezierPath {
        platform.never()
    }

    /// `AppKit.NSBezierPath.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSBezierPath.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `AppKit.NSBezierPath.ElementType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSBezierPath.ElementType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsBezierPathElementType(pub usize);

impl NsBezierPathElementType {
    /// `AppKit.NSBezierPath.ElementType.moveTo`.
    pub const MOVE_TO: NsBezierPathElementType = NsBezierPathElementType(0);

    /// `AppKit.NSBezierPath.ElementType.lineTo`.
    pub const LINE_TO: NsBezierPathElementType = NsBezierPathElementType(1);

    /// `AppKit.NSBezierPath.ElementType.cubicCurveTo`.
    pub const CUBIC_CURVE_TO: NsBezierPathElementType = NsBezierPathElementType(2);

    /// `AppKit.NSBezierPath.ElementType.closePath`.
    pub const CLOSE_PATH: NsBezierPathElementType = NsBezierPathElementType(3);

    /// `AppKit.NSBezierPath.ElementType.quadraticCurveTo`.
    pub const QUADRATIC_CURVE_TO: NsBezierPathElementType = NsBezierPathElementType(4);
}

/// `AppKit.NSBezierPath.LineCapStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSBezierPath.LineCapStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsBezierPathLineCapStyle(pub usize);

impl NsBezierPathLineCapStyle {
    /// `AppKit.NSBezierPath.LineCapStyle.butt`.
    pub const BUTT: NsBezierPathLineCapStyle = NsBezierPathLineCapStyle(0);

    /// `AppKit.NSBezierPath.LineCapStyle.round`.
    pub const ROUND: NsBezierPathLineCapStyle = NsBezierPathLineCapStyle(1);

    /// `AppKit.NSBezierPath.LineCapStyle.square`.
    pub const SQUARE: NsBezierPathLineCapStyle = NsBezierPathLineCapStyle(2);
}

/// `AppKit.NSBezierPath.LineJoinStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSBezierPath.LineJoinStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsBezierPathLineJoinStyle(pub usize);

impl NsBezierPathLineJoinStyle {
    /// `AppKit.NSBezierPath.LineJoinStyle.miter`.
    pub const MITER: NsBezierPathLineJoinStyle = NsBezierPathLineJoinStyle(0);

    /// `AppKit.NSBezierPath.LineJoinStyle.round`.
    pub const ROUND: NsBezierPathLineJoinStyle = NsBezierPathLineJoinStyle(1);

    /// `AppKit.NSBezierPath.LineJoinStyle.bevel`.
    pub const BEVEL: NsBezierPathLineJoinStyle = NsBezierPathLineJoinStyle(2);
}

/// `AppKit.NSBezierPath.WindingRule`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSBezierPath.WindingRule")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsBezierPathWindingRule(pub usize);

impl NsBezierPathWindingRule {
    /// `AppKit.NSBezierPath.WindingRule.nonZero`.
    pub const NON_ZERO: NsBezierPathWindingRule = NsBezierPathWindingRule(0);

    /// `AppKit.NSBezierPath.WindingRule.evenOdd`.
    pub const EVEN_ODD: NsBezierPathWindingRule = NsBezierPathWindingRule(1);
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
