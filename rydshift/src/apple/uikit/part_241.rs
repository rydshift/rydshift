// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiListContentConfigurationTextProperties {
    /// Sets `UIKit.UIListContentConfiguration.TextProperties.lineBreakMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakMode", set))]
    pub fn set_line_break_mode(&mut self, value: NsLineBreakMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.numberOfLines`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfLines"))]
    pub fn number_of_lines(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.TextProperties.numberOfLines`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfLines", set))]
    pub fn set_number_of_lines(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.adjustsFontSizeToFitWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "adjustsFontSizeToFitWidth"))]
    pub fn adjusts_font_size_to_fit_width(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.TextProperties.adjustsFontSizeToFitWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "adjustsFontSizeToFitWidth", set)
    )]
    pub fn set_adjusts_font_size_to_fit_width(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.minimumScaleFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumScaleFactor"))]
    pub fn minimum_scale_factor(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.TextProperties.minimumScaleFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumScaleFactor", set))]
    pub fn set_minimum_scale_factor(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.allowsDefaultTighteningForTruncation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsDefaultTighteningForTruncation")
    )]
    pub fn allows_default_tightening_for_truncation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.TextProperties.allowsDefaultTighteningForTruncation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsDefaultTighteningForTruncation", set)
    )]
    pub fn set_allows_default_tightening_for_truncation(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.adjustsFontForContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "adjustsFontForContentSizeCategory")
    )]
    pub fn adjusts_font_for_content_size_category(&self) -> bool {
        match self.absent {}
    }
}

impl UiListContentConfigurationTextProperties {
    /// Sets `UIKit.UIListContentConfiguration.TextProperties.adjustsFontForContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "adjustsFontForContentSizeCategory", set)
    )]
    pub fn set_adjusts_font_for_content_size_category(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.showsExpansionTextWhenTruncated`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsExpansionTextWhenTruncated")
    )]
    pub fn shows_expansion_text_when_truncated(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.TextProperties.showsExpansionTextWhenTruncated`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsExpansionTextWhenTruncated", set)
    )]
    pub fn set_shows_expansion_text_when_truncated(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.transform`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transform"))]
    pub fn transform(&self) -> UiListContentConfigurationTextPropertiesTextTransform {
        match self.absent {}
    }

    /// Sets `UIKit.UIListContentConfiguration.TextProperties.transform`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transform", set))]
    pub fn set_transform(&mut self, value: UiListContentConfigurationTextPropertiesTextTransform) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIListContentConfiguration.TextProperties.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `UIKit.UIListContentConfiguration.TextProperties.TextAlignment`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIListContentConfiguration.TextProperties.TextAlignment")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiListContentConfigurationTextPropertiesTextAlignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "natural"))]
    Natural,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "center"))]
    Center,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "justified"))]
    Justified,
}

/// `UIKit.UIListContentConfiguration.TextProperties.TextTransform`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIListContentConfiguration.TextProperties.TextTransform")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiListContentConfigurationTextPropertiesTextTransform {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "uppercase"))]
    Uppercase,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "lowercase"))]
    Lowercase,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "capitalized"))]
    Capitalized,
}

/// `UIKit.UIListContentView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIListContentView", main_actor)
)]
pub struct UiListContentView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiListContentView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiListContentView {
    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIListContentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiListContentView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiListContentView) -> bool {
        let _ = other;
        match self.absent {}
    }
}
