// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiSlider {
    /// Sets `UIKit.UISlider.minimumValueImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumValueImage", set))]
    pub fn set_minimum_value_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISlider.maximumValueImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumValueImage"))]
    pub fn maximum_value_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UISlider.maximumValueImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumValueImage", set))]
    pub fn set_maximum_value_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISlider.isContinuous`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isContinuous"))]
    pub fn is_continuous(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISlider.isContinuous`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isContinuous", set))]
    pub fn set_is_continuous(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISlider.minimumTrackTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumTrackTintColor"))]
    pub fn minimum_track_tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UISlider.minimumTrackTintColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumTrackTintColor", set)
    )]
    pub fn set_minimum_track_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISlider.maximumTrackTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumTrackTintColor"))]
    pub fn maximum_track_tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UISlider.maximumTrackTintColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumTrackTintColor", set)
    )]
    pub fn set_maximum_track_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISlider.thumbTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "thumbTintColor"))]
    pub fn thumb_tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }
}
