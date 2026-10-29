// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl LocalizedStringKey {
    /// `SwiftUI.LocalizedStringKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, value: &str) -> LocalizedStringKey {
        let _ = value;
        platform.never()
    }

    /// `SwiftUI.LocalizedStringKey.init(stringLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stringLiteral:)"))]
    pub fn with_string_literal(platform: Platform, value: &str) -> LocalizedStringKey {
        let _ = value;
        platform.never()
    }

    /// `SwiftUI.LocalizedStringKey.init(stringInterpolation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stringInterpolation:)"))]
    pub fn with_string_interpolation(
        platform: Platform,
        string_interpolation: &LocalizedStringKeyStringInterpolation,
    ) -> LocalizedStringKey {
        let _ = string_interpolation;
        platform.never()
    }
}

/// `SwiftUI.LocalizedStringKey.StringInterpolation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.LocalizedStringKey.StringInterpolation")
)]
pub struct LocalizedStringKeyStringInterpolation {
    pub(crate) absent: Absent,
}

impl Clone for LocalizedStringKeyStringInterpolation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LocalizedStringKeyStringInterpolation {
    /// `SwiftUI.LocalizedStringKey.StringInterpolation.init(literalCapacity:interpolationCount:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(literalCapacity:interpolationCount:)")
    )]
    pub fn with_literal_capacity_interpolation_count(
        platform: Platform,
        literal_capacity: isize,
        interpolation_count: isize,
    ) -> LocalizedStringKeyStringInterpolation {
        let _ = (literal_capacity, interpolation_count);
        platform.never()
    }

    /// `SwiftUI.LocalizedStringKey.StringInterpolation.appendLiteral(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendLiteral(_:)"))]
    pub fn append_literal(&mut self, literal: &str) {
        let _ = literal;
        match self.absent {}
    }

    /// `SwiftUI.LocalizedStringKey.StringInterpolation.appendInterpolation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendInterpolation(_:)"))]
    pub fn append_interpolation_str(&mut self, string: &str) {
        let _ = string;
        match self.absent {}
    }

    /// `SwiftUI.LocalizedStringKey.StringInterpolation.appendInterpolation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendInterpolation(_:)"))]
    pub fn append_interpolation_text(&mut self, text: &Text) {
        let _ = text;
        match self.absent {}
    }

    /// `SwiftUI.LocalizedStringKey.StringInterpolation.appendInterpolation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendInterpolation(_:)"))]
    pub fn append_interpolation_attributed_string(&mut self, attributed_string: &AttributedString) {
        let _ = attributed_string;
        match self.absent {}
    }

    /// `SwiftUI.LocalizedStringKey.StringInterpolation.appendInterpolation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendInterpolation(_:)"))]
    pub fn append_interpolation_attributed_substring(
        &mut self,
        attributed_substring: &AttributedSubstring,
    ) {
        let _ = attributed_substring;
        match self.absent {}
    }

    /// `SwiftUI.LocalizedStringKey.StringInterpolation.appendInterpolation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendInterpolation(_:)"))]
    pub fn append_interpolation_localized_string_resource(
        &mut self,
        resource: &LocalizedStringResource,
    ) {
        let _ = resource;
        match self.absent {}
    }

    /// `SwiftUI.LocalizedStringKey.StringInterpolation.appendInterpolation(accessibilityName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendInterpolation(accessibilityName:)")
    )]
    pub fn append_interpolation_accessibility_name(&mut self, color: &Color) {
        let _ = color;
        match self.absent {}
    }

    /// `SwiftUI.LocalizedStringKey.StringInterpolation.appendInterpolation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendInterpolation(_:)"))]
    pub fn append_interpolation_image(&mut self, image: &Image) {
        let _ = image;
        match self.absent {}
    }

    /// `SwiftUI.LocalizedStringKey.StringInterpolation.appendInterpolation(_:style:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendInterpolation(_:style:)")
    )]
    pub fn append_interpolation_style(&mut self, date: &Date, style: &TextDateStyle) {
        let _ = (date, style);
        match self.absent {}
    }
}

impl LocalizedStringKeyStringInterpolation {
    /// `SwiftUI.LocalizedStringKey.StringInterpolation.appendInterpolation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendInterpolation(_:)"))]
    pub fn append_interpolation_date_interval(&mut self, interval: &DateInterval) {
        let _ = interval;
        match self.absent {}
    }
}

/// `SwiftUI.LongPressGesture`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.LongPressGesture"))]
pub struct LongPressGesture {
    pub(crate) absent: Absent,
}

impl Clone for LongPressGesture {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LongPressGesture {
    /// `SwiftUI.LongPressGesture.minimumDuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumDuration"))]
    pub fn minimum_duration(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.LongPressGesture.minimumDuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumDuration", set))]
    pub fn set_minimum_duration(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.LongPressGesture.maximumDistance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumDistance"))]
    pub fn maximum_distance(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.LongPressGesture.maximumDistance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumDistance", set))]
    pub fn set_maximum_distance(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.LongPressGesture.init(minimumDuration:maximumDistance:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(minimumDuration:maximumDistance:)")
    )]
    pub fn with_minimum_duration_maximum_distance(
        platform: Platform,
        minimum_duration: f64,
        maximum_distance: f64,
    ) -> LongPressGesture {
        let _ = (minimum_duration, maximum_distance);
        platform.never()
    }
}

/// `SwiftUI.MagnifyGesture`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.MagnifyGesture"))]
pub struct MagnifyGesture {
    pub(crate) absent: Absent,
}

impl Clone for MagnifyGesture {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
