// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSGlyphStorage`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSGlyphStorage"))]
pub struct AnyNsGlyphStorage {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsGlyphStorage {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsGlyphStorage {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsGlyphStorage) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSGradient`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSGradient"))]
pub struct NsGradient {
    pub(crate) absent: Absent,
}

impl Clone for NsGradient {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsGradient {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSGradient`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsGradient> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsGradient) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsGradient {
    /// `AppKit.NSGradient.init(starting:ending:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(starting:ending:)"))]
    pub fn with_starting_ending(
        platform: Platform,
        starting_color: &NsColor,
        ending_color: &NsColor,
    ) -> Option<NsGradient> {
        let _ = (starting_color, ending_color);
        platform.never()
    }

    /// `AppKit.NSGradient.init(colors:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(colors:)"))]
    pub fn with_colors(platform: Platform, color_array: &[&NsColor]) -> Option<NsGradient> {
        let _ = color_array;
        platform.never()
    }

    /// `AppKit.NSGradient.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsGradient> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSGradient.draw(from:to:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(from:to:options:)"))]
    pub fn draw_from_to_options(
        &self,
        starting_point: CgPoint,
        ending_point: CgPoint,
        options: NsGradientDrawingOptions,
    ) {
        let _ = (starting_point, ending_point, options);
        match self.absent {}
    }

    /// `AppKit.NSGradient.draw(in:angle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(in:angle:)"))]
    pub fn draw_in_angle_cg_rect(&self, rect: CgRect, angle: f64) {
        let _ = (rect, angle);
        match self.absent {}
    }

    /// `AppKit.NSGradient.draw(in:angle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(in:angle:)"))]
    pub fn draw_in_angle_ns_bezier_path(&self, path: &NsBezierPath, angle: f64) {
        let _ = (path, angle);
        match self.absent {}
    }

    /// `AppKit.NSGradient.draw(fromCenter:radius:toCenter:radius:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "draw(fromCenter:radius:toCenter:radius:options:)")
    )]
    pub fn draw_from_center_radius_to_center_radius_options(
        &self,
        start_center: CgPoint,
        start_radius: f64,
        end_center: CgPoint,
        end_radius: f64,
        options: NsGradientDrawingOptions,
    ) {
        let _ = (start_center, start_radius, end_center, end_radius, options);
        match self.absent {}
    }

    /// `AppKit.NSGradient.draw(in:relativeCenterPosition:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "draw(in:relativeCenterPosition:)")
    )]
    pub fn draw_in_relative_center_position_cg_rect(
        &self,
        rect: CgRect,
        relative_center_position: CgPoint,
    ) {
        let _ = (rect, relative_center_position);
        match self.absent {}
    }

    /// `AppKit.NSGradient.draw(in:relativeCenterPosition:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "draw(in:relativeCenterPosition:)")
    )]
    pub fn draw_in_relative_center_position_ns_bezier_path(
        &self,
        path: &NsBezierPath,
        relative_center_position: CgPoint,
    ) {
        let _ = (path, relative_center_position);
        match self.absent {}
    }

    /// `AppKit.NSGradient.colorSpace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorSpace"))]
    pub fn color_space(&self) -> NsColorSpace {
        match self.absent {}
    }
}

impl NsGradient {
    /// `AppKit.NSGradient.numberOfColorStops`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfColorStops"))]
    pub fn number_of_color_stops(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSGradient.interpolatedColor(atLocation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "interpolatedColor(atLocation:)")
    )]
    pub fn interpolated_color(&self, location: f64) -> NsColor {
        let _ = location;
        match self.absent {}
    }

    /// `AppKit.NSGradient.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsGradient {
        platform.never()
    }

    /// `AppKit.NSGradient.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSGradient.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `AppKit.NSGradient.DrawingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSGradient.DrawingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsGradientDrawingOptions(pub usize);

impl std::ops::BitOr for NsGradientDrawingOptions {
    type Output = NsGradientDrawingOptions;

    fn bitor(self, other: NsGradientDrawingOptions) -> NsGradientDrawingOptions {
        NsGradientDrawingOptions(self.0 | other.0)
    }
}

impl NsGradientDrawingOptions {
    /// `AppKit.NSGradient.DrawingOptions.drawsBeforeStartingLocation`.
    pub const DRAWS_BEFORE_STARTING_LOCATION: NsGradientDrawingOptions =
        NsGradientDrawingOptions(1);

    /// `AppKit.NSGradient.DrawingOptions.drawsAfterEndingLocation`.
    pub const DRAWS_AFTER_ENDING_LOCATION: NsGradientDrawingOptions = NsGradientDrawingOptions(2);
}
