// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Path {
    /// `SwiftUICore.Path.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Path {
        platform.never()
    }

    /// `SwiftUICore.Path.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_cg_path(platform: Platform, path: &CgPath) -> Path {
        let _ = path;
        platform.never()
    }

    /// `SwiftUICore.Path.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_cg_mutable_path(platform: Platform, path: &CgMutablePath) -> Path {
        let _ = path;
        platform.never()
    }

    /// `SwiftUICore.Path.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_cg_rect(platform: Platform, rect: CgRect) -> Path {
        let _ = rect;
        platform.never()
    }

    /// `SwiftUICore.Path.init(roundedRect:cornerSize:style:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(roundedRect:cornerSize:style:)")
    )]
    pub fn with_rounded_rect_corner_size_style(
        platform: Platform,
        rect: CgRect,
        corner_size: CgSize,
        style: RoundedCornerStyle,
    ) -> Path {
        let _ = (rect, corner_size, style);
        platform.never()
    }

    /// `SwiftUICore.Path.init(roundedRect:cornerRadius:style:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(roundedRect:cornerRadius:style:)")
    )]
    pub fn with_rounded_rect_corner_radius_style(
        platform: Platform,
        rect: CgRect,
        corner_radius: f64,
        style: RoundedCornerStyle,
    ) -> Path {
        let _ = (rect, corner_radius, style);
        platform.never()
    }

    /// `SwiftUICore.Path.init(roundedRect:cornerRadii:style:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(roundedRect:cornerRadii:style:)")
    )]
    pub fn with_rounded_rect_corner_radii_style(
        platform: Platform,
        rect: CgRect,
        corner_radii: &RectangleCornerRadii,
        style: RoundedCornerStyle,
    ) -> Path {
        let _ = (rect, corner_radii, style);
        platform.never()
    }

    /// `SwiftUICore.Path.init(ellipseIn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(ellipseIn:)"))]
    pub fn with_ellipse_in(platform: Platform, rect: CgRect) -> Path {
        let _ = rect;
        platform.never()
    }

    /// `SwiftUICore.Path.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_str(platform: Platform, string: &str) -> Option<Path> {
        let _ = string;
        platform.never()
    }

    /// `SwiftUICore.Path.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }
}

impl Path {
    /// `SwiftUICore.Path.cgPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cgPath"))]
    pub fn cg_path(&self) -> CgPath {
        match self.absent {}
    }

    /// `SwiftUICore.Path.isEmpty`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEmpty"))]
    pub fn is_empty(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUICore.Path.boundingRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "boundingRect"))]
    pub fn bounding_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `SwiftUICore.Path.contains(_:eoFill:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:eoFill:)"))]
    pub fn contains(&self, p: CgPoint, eo_fill: bool) -> bool {
        let _ = (p, eo_fill);
        match self.absent {}
    }

    /// `SwiftUICore.Path.strokedPath(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "strokedPath(_:)"))]
    pub fn stroked_path(&self, style: &StrokeStyle) -> Path {
        let _ = style;
        match self.absent {}
    }

    /// `SwiftUICore.Path.trimmedPath(from:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "trimmedPath(from:to:)"))]
    pub fn trimmed_path(&self, from: f64, to: f64) -> Path {
        let _ = (from, to);
        match self.absent {}
    }

    /// `SwiftUICore.Path.path(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "path(in:)"))]
    pub fn path(&self, value: CgRect) -> Path {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Path.move(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "move(to:)"))]
    pub fn move_(&mut self, end: CgPoint) {
        let _ = end;
        match self.absent {}
    }

    /// `SwiftUICore.Path.addLine(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addLine(to:)"))]
    pub fn add_line(&mut self, end: CgPoint) {
        let _ = end;
        match self.absent {}
    }

    /// `SwiftUICore.Path.addQuadCurve(to:control:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addQuadCurve(to:control:)"))]
    pub fn add_quad_curve(&mut self, end: CgPoint, control: CgPoint) {
        let _ = (end, control);
        match self.absent {}
    }
}
