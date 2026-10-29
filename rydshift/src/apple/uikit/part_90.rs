// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiBezierPath {
    /// `UIKit.UIBezierPath.isEmpty`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEmpty"))]
    pub fn is_empty(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.bounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounds"))]
    pub fn bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.currentPoint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentPoint"))]
    pub fn current_point(&self) -> CgPoint {
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, point: CgPoint) -> bool {
        let _ = point;
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.lineWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineWidth"))]
    pub fn line_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIBezierPath.lineWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineWidth", set))]
    pub fn set_line_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.lineCapStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineCapStyle"))]
    pub fn line_cap_style(&self) -> CgLineCap {
        match self.absent {}
    }

    /// Sets `UIKit.UIBezierPath.lineCapStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineCapStyle", set))]
    pub fn set_line_cap_style(&self, value: CgLineCap) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.lineJoinStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineJoinStyle"))]
    pub fn line_join_style(&self) -> CgLineJoin {
        match self.absent {}
    }

    /// Sets `UIKit.UIBezierPath.lineJoinStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineJoinStyle", set))]
    pub fn set_line_join_style(&self, value: CgLineJoin) {
        let _ = value;
        match self.absent {}
    }
}

impl UiBezierPath {
    /// `UIKit.UIBezierPath.miterLimit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "miterLimit"))]
    pub fn miter_limit(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIBezierPath.miterLimit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "miterLimit", set))]
    pub fn set_miter_limit(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.flatness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "flatness"))]
    pub fn flatness(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIBezierPath.flatness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "flatness", set))]
    pub fn set_flatness(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.usesEvenOddFillRule`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesEvenOddFillRule"))]
    pub fn uses_even_odd_fill_rule(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIBezierPath.usesEvenOddFillRule`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesEvenOddFillRule", set))]
    pub fn set_uses_even_odd_fill_rule(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.fill()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fill()"))]
    pub fn fill(&self) {
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.stroke()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stroke()"))]
    pub fn stroke(&self) {
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.fill(with:alpha:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fill(with:alpha:)"))]
    pub fn fill_with_alpha(&self, blend_mode: CgBlendMode, alpha: f64) {
        let _ = (blend_mode, alpha);
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.stroke(with:alpha:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stroke(with:alpha:)"))]
    pub fn stroke_with_alpha(&self, blend_mode: CgBlendMode, alpha: f64) {
        let _ = (blend_mode, alpha);
        match self.absent {}
    }
}

impl UiBezierPath {
    /// `UIKit.UIBezierPath.addClip()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addClip()"))]
    pub fn add_clip(&self) {
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UIBezierPath.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `UIKit.UIBlurEffect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIBlurEffect", main_actor)
)]
pub struct UiBlurEffect {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiBlurEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiBlurEffect {
    /// The value as a `UIKit.UIVisualEffect`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_visual_effect(&self) -> UiVisualEffect {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIBlurEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiBlurEffect> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiBlurEffect) -> bool {
        let _ = other;
        match self.absent {}
    }
}
