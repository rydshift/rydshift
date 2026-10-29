// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.Text.Layout.TypographicBounds`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.Text.Layout.TypographicBounds")
)]
pub struct TextLayoutTypographicBounds {
    pub(crate) absent: Absent,
}

impl Clone for TextLayoutTypographicBounds {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TextLayoutTypographicBounds {
    /// `SwiftUI.Text.Layout.TypographicBounds.origin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "origin"))]
    pub fn origin(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `SwiftUI.Text.Layout.TypographicBounds.origin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "origin", set))]
    pub fn set_origin(&mut self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Text.Layout.TypographicBounds.width`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "width"))]
    pub fn width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.Text.Layout.TypographicBounds.width`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "width", set))]
    pub fn set_width(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Text.Layout.TypographicBounds.ascent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ascent"))]
    pub fn ascent(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.Text.Layout.TypographicBounds.ascent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ascent", set))]
    pub fn set_ascent(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Text.Layout.TypographicBounds.descent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "descent"))]
    pub fn descent(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.Text.Layout.TypographicBounds.descent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "descent", set))]
    pub fn set_descent(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Text.Layout.TypographicBounds.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leading"))]
    pub fn leading(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.Text.Layout.TypographicBounds.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leading", set))]
    pub fn set_leading(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl TextLayoutTypographicBounds {
    /// `SwiftUI.Text.Layout.TypographicBounds.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> TextLayoutTypographicBounds {
        platform.never()
    }

    /// `SwiftUI.Text.Layout.TypographicBounds.rect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rect"))]
    pub fn rect(&self) -> CgRect {
        match self.absent {}
    }
}

/// `SwiftUI.Text.LineStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Text.LineStyle"))]
pub struct TextLineStyle {
    pub(crate) absent: Absent,
}

impl Clone for TextLineStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TextLineStyle {
    /// `SwiftUI.Text.LineStyle.init(pattern:color:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(pattern:color:)"))]
    pub fn with_pattern_color(
        platform: Platform,
        pattern: &TextLineStylePattern,
        color: Option<&Color>,
    ) -> TextLineStyle {
        let _ = (pattern, color);
        platform.never()
    }

    /// `SwiftUI.Text.LineStyle.single`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "single"))]
    pub fn single(platform: Platform) -> TextLineStyle {
        platform.never()
    }

    /// `SwiftUI.Text.LineStyle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.Text.LineStyle.Pattern`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.Text.LineStyle.Pattern")
)]
pub struct TextLineStylePattern {
    pub(crate) absent: Absent,
}

impl Clone for TextLineStylePattern {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TextLineStylePattern {
    /// `SwiftUI.Text.LineStyle.Pattern.solid`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "solid"))]
    pub fn solid(platform: Platform) -> TextLineStylePattern {
        platform.never()
    }

    /// `SwiftUI.Text.LineStyle.Pattern.dot`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "dot"))]
    pub fn dot(platform: Platform) -> TextLineStylePattern {
        platform.never()
    }

    /// `SwiftUI.Text.LineStyle.Pattern.dash`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "dash"))]
    pub fn dash(platform: Platform) -> TextLineStylePattern {
        platform.never()
    }

    /// `SwiftUI.Text.LineStyle.Pattern.dashDot`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "dashDot"))]
    pub fn dash_dot(platform: Platform) -> TextLineStylePattern {
        platform.never()
    }

    /// `SwiftUI.Text.LineStyle.Pattern.dashDotDot`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "dashDotDot"))]
    pub fn dash_dot_dot(platform: Platform) -> TextLineStylePattern {
        platform.never()
    }
}

/// `SwiftUI.TextProxy`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.TextProxy"))]
pub struct TextProxy {
    pub(crate) absent: Absent,
}

impl Clone for TextProxy {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TextProxy {
    /// `SwiftUI.TextProxy.sizeThatFits(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sizeThatFits(_:)"))]
    pub fn size_that_fits(&self, proposal: &ProposedViewSize) -> CgSize {
        let _ = proposal;
        match self.absent {}
    }
}
