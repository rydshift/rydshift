// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl EnvironmentValues {
    /// Sets `SwiftUICore.EnvironmentValues.backgroundProminence`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundProminence", set))]
    pub fn set_background_prominence(&mut self, value: &BackgroundProminence) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.backgroundStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundStyle"))]
    pub fn background_style(&self) -> Option<AnyShapeStyle> {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.backgroundStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundStyle", set))]
    pub fn set_background_style(&mut self, value: Option<&AnyShapeStyle>) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.appearsActive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appearsActive"))]
    pub fn appears_active(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.appearsActive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appearsActive", set))]
    pub fn set_appears_active(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> EnvironmentValues {
        platform.never()
    }

    /// `SwiftUICore.EnvironmentValues.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.dynamicTypeSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dynamicTypeSize"))]
    pub fn dynamic_type_size(&self) -> DynamicTypeSize {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.dynamicTypeSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dynamicTypeSize", set))]
    pub fn set_dynamic_type_size(&mut self, value: DynamicTypeSize) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.headerProminence`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerProminence"))]
    pub fn header_prominence(&self) -> Prominence {
        match self.absent {}
    }
}

impl EnvironmentValues {
    /// Sets `SwiftUICore.EnvironmentValues.headerProminence`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerProminence", set))]
    pub fn set_header_prominence(&mut self, value: Prominence) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.allowedDynamicRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedDynamicRange"))]
    pub fn allowed_dynamic_range(&self) -> Option<ImageDynamicRange> {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.allowedDynamicRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedDynamicRange", set))]
    pub fn set_allowed_dynamic_range(&mut self, value: Option<&ImageDynamicRange>) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.symbolVariants`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "symbolVariants"))]
    pub fn symbol_variants(&self) -> SymbolVariants {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.symbolVariants`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "symbolVariants", set))]
    pub fn set_symbol_variants(&mut self, value: &SymbolVariants) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.contentTransition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentTransition"))]
    pub fn content_transition(&self) -> ContentTransition {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.contentTransition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentTransition", set))]
    pub fn set_content_transition(&mut self, value: &ContentTransition) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.contentTransitionAddsDrawingGroup`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentTransitionAddsDrawingGroup")
    )]
    pub fn content_transition_adds_drawing_group(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.contentTransitionAddsDrawingGroup`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentTransitionAddsDrawingGroup", set)
    )]
    pub fn set_content_transition_adds_drawing_group(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font"))]
    pub fn font(&self) -> Option<Font> {
        match self.absent {}
    }
}

impl EnvironmentValues {
    /// Sets `SwiftUICore.EnvironmentValues.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font", set))]
    pub fn set_font(&mut self, value: Option<&Font>) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.imageScale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageScale"))]
    pub fn image_scale(&self) -> ImageScale {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.imageScale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageScale", set))]
    pub fn set_image_scale(&mut self, value: ImageScale) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.displayScale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayScale"))]
    pub fn display_scale(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.displayScale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayScale", set))]
    pub fn set_display_scale(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.pixelLength`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pixelLength"))]
    pub fn pixel_length(&self) -> f64 {
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.legibilityWeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "legibilityWeight"))]
    pub fn legibility_weight(&self) -> Option<LegibilityWeight> {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.legibilityWeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "legibilityWeight", set))]
    pub fn set_legibility_weight(&mut self, value: Option<LegibilityWeight>) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.EnvironmentValues.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Locale {
        match self.absent {}
    }

    /// Sets `SwiftUICore.EnvironmentValues.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&mut self, value: &Locale) {
        let _ = value;
        match self.absent {}
    }
}
