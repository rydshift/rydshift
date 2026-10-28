// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSimpleTextPrintFormatter {
    /// `UIKit.UISimpleTextPrintFormatter.init(text:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(text:)"))]
    pub fn with_text(platform: Platform, text: &str) -> UiSimpleTextPrintFormatter {
        let _ = text;
        platform.never()
    }

    /// `UIKit.UISimpleTextPrintFormatter.init(attributedText:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(attributedText:)"))]
    pub fn with_attributed_text(
        platform: Platform,
        attributed_text: &NsAttributedString,
    ) -> UiSimpleTextPrintFormatter {
        let _ = attributed_text;
        platform.never()
    }

    /// `UIKit.UISimpleTextPrintFormatter.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text"))]
    pub fn text(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UISimpleTextPrintFormatter.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text", set))]
    pub fn set_text(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISimpleTextPrintFormatter.attributedText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedText"))]
    pub fn attributed_text(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `UIKit.UISimpleTextPrintFormatter.attributedText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedText", set))]
    pub fn set_attributed_text(&self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISimpleTextPrintFormatter.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font"))]
    pub fn font(&self) -> Option<UiFont> {
        match self.absent {}
    }

    /// Sets `UIKit.UISimpleTextPrintFormatter.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font", set))]
    pub fn set_font(&self, value: Option<&UiFont>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISimpleTextPrintFormatter.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color"))]
    pub fn color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UISimpleTextPrintFormatter.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color", set))]
    pub fn set_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiSimpleTextPrintFormatter {
    /// `UIKit.UISimpleTextPrintFormatter.textAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textAlignment"))]
    pub fn text_alignment(&self) -> NsTextAlignment {
        match self.absent {}
    }

    /// Sets `UIKit.UISimpleTextPrintFormatter.textAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textAlignment", set))]
    pub fn set_text_alignment(&self, value: NsTextAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISimpleTextPrintFormatter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiSimpleTextPrintFormatter {
        platform.never()
    }
}

/// `UIKit.UISlider`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UISlider", main_actor))]
pub struct UiSlider {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSlider {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSlider {
    /// The value as a `UIKit.UIControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_control(&self) -> UiControl {
        match self.absent {}
    }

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

    /// The value, where `object` is a `UIKit.UISlider`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSlider> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSlider) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSlider {
    /// `UIKit.UISlider.behavioralStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "behavioralStyle"))]
    pub fn behavioral_style(&self) -> UiBehavioralStyle {
        match self.absent {}
    }

    /// `UIKit.UISlider.preferredBehavioralStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredBehavioralStyle"))]
    pub fn preferred_behavioral_style(&self) -> UiBehavioralStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UISlider.preferredBehavioralStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredBehavioralStyle", set)
    )]
    pub fn set_preferred_behavioral_style(&self, value: UiBehavioralStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISlider.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "value"))]
    pub fn value(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `UIKit.UISlider.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "value", set))]
    pub fn set_value(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISlider.minimumValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumValue"))]
    pub fn minimum_value(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `UIKit.UISlider.minimumValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumValue", set))]
    pub fn set_minimum_value(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISlider.maximumValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumValue"))]
    pub fn maximum_value(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `UIKit.UISlider.maximumValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumValue", set))]
    pub fn set_maximum_value(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISlider.minimumValueImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumValueImage"))]
    pub fn minimum_value_image(&self) -> Option<UiImage> {
        match self.absent {}
    }
}
