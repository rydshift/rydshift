// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIBackgroundFetchResult")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiBackgroundFetchResult {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "newData"))]
    NewData,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "noData"))]
    NoData,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "failed"))]
    Failed,
}

/// `UIKit.UIBackgroundRefreshStatus`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIBackgroundRefreshStatus")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiBackgroundRefreshStatus {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "restricted"))]
    Restricted,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "denied"))]
    Denied,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "available"))]
    Available,
}

/// `UIKit.UIBackgroundTaskIdentifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIBackgroundTaskIdentifier")
)]
pub struct UiBackgroundTaskIdentifier {
    pub(crate) absent: Absent,
}

impl Clone for UiBackgroundTaskIdentifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiBackgroundTaskIdentifier {
    /// `UIKit.UIBackgroundTaskIdentifier.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> UiBackgroundTaskIdentifier {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIBackgroundTaskIdentifier.invalid`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "invalid"))]
    pub fn invalid(platform: Platform) -> UiBackgroundTaskIdentifier {
        platform.never()
    }
}
