// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiBackgroundConfiguration {
    /// Sets `UIKit.UIBackgroundConfiguration.backgroundInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundInsets", set))]
    pub fn set_background_insets(&mut self, value: NsDirectionalEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBackgroundConfiguration.edgesAddingLayoutMarginsToBackgroundInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "edgesAddingLayoutMarginsToBackgroundInsets")
    )]
    pub fn edges_adding_layout_margins_to_background_insets(&self) -> NsDirectionalRectEdge {
        match self.absent {}
    }

    /// Sets `UIKit.UIBackgroundConfiguration.edgesAddingLayoutMarginsToBackgroundInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "edgesAddingLayoutMarginsToBackgroundInsets", set)
    )]
    pub fn set_edges_adding_layout_margins_to_background_insets(
        &mut self,
        value: NsDirectionalRectEdge,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBackgroundConfiguration.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBackgroundConfiguration.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&mut self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBackgroundConfiguration.backgroundColorTransformer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundColorTransformer")
    )]
    pub fn background_color_transformer(&self) -> Option<UiConfigurationColorTransformer> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBackgroundConfiguration.backgroundColorTransformer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundColorTransformer", set)
    )]
    pub fn set_background_color_transformer(
        &mut self,
        value: Option<&UiConfigurationColorTransformer>,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBackgroundConfiguration.resolvedBackgroundColor(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "resolvedBackgroundColor(for:)")
    )]
    pub fn resolved_background_color(&self, tint_color: &UiColor) -> UiColor {
        let _ = tint_color;
        match self.absent {}
    }

    /// `UIKit.UIBackgroundConfiguration.visualEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visualEffect"))]
    pub fn visual_effect(&self) -> Option<UiVisualEffect> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBackgroundConfiguration.visualEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visualEffect", set))]
    pub fn set_visual_effect(&mut self, value: Option<&UiVisualEffect>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiBackgroundConfiguration {
    /// `UIKit.UIBackgroundConfiguration.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBackgroundConfiguration.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&mut self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBackgroundConfiguration.imageContentMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageContentMode"))]
    pub fn image_content_mode(&self) -> UiViewContentMode {
        match self.absent {}
    }

    /// Sets `UIKit.UIBackgroundConfiguration.imageContentMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageContentMode", set))]
    pub fn set_image_content_mode(&mut self, value: UiViewContentMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBackgroundConfiguration.strokeColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "strokeColor"))]
    pub fn stroke_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBackgroundConfiguration.strokeColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "strokeColor", set))]
    pub fn set_stroke_color(&mut self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBackgroundConfiguration.strokeColorTransformer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "strokeColorTransformer"))]
    pub fn stroke_color_transformer(&self) -> Option<UiConfigurationColorTransformer> {
        match self.absent {}
    }

    /// Sets `UIKit.UIBackgroundConfiguration.strokeColorTransformer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "strokeColorTransformer", set)
    )]
    pub fn set_stroke_color_transformer(
        &mut self,
        value: Option<&UiConfigurationColorTransformer>,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBackgroundConfiguration.resolvedStrokeColor(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resolvedStrokeColor(for:)"))]
    pub fn resolved_stroke_color(&self, tint_color: &UiColor) -> UiColor {
        let _ = tint_color;
        match self.absent {}
    }

    /// `UIKit.UIBackgroundConfiguration.strokeWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "strokeWidth"))]
    pub fn stroke_width(&self) -> f64 {
        match self.absent {}
    }
}

impl UiBackgroundConfiguration {
    /// Sets `UIKit.UIBackgroundConfiguration.strokeWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "strokeWidth", set))]
    pub fn set_stroke_width(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBackgroundConfiguration.strokeOutset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "strokeOutset"))]
    pub fn stroke_outset(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIBackgroundConfiguration.strokeOutset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "strokeOutset", set))]
    pub fn set_stroke_outset(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBackgroundConfiguration.shadowProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowProperties"))]
    pub fn shadow_properties(&self) -> UiShadowProperties {
        match self.absent {}
    }

    /// Sets `UIKit.UIBackgroundConfiguration.shadowProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowProperties", set))]
    pub fn set_shadow_properties(&mut self, value: &UiShadowProperties) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIBackgroundConfiguration.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIBackgroundConfiguration.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIBackgroundConfiguration.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `UIKit.UIBackgroundFetchResult`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIBackgroundFetchResult"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiBackgroundFetchResult(pub usize);

impl UiBackgroundFetchResult {
    /// `UIKit.UIBackgroundFetchResult.newData`.
    pub const NEW_DATA: UiBackgroundFetchResult = UiBackgroundFetchResult(0);

    /// `UIKit.UIBackgroundFetchResult.noData`.
    pub const NO_DATA: UiBackgroundFetchResult = UiBackgroundFetchResult(1);

    /// `UIKit.UIBackgroundFetchResult.failed`.
    pub const FAILED: UiBackgroundFetchResult = UiBackgroundFetchResult(2);
}
