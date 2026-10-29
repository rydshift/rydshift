// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSliderCell {
    /// `AppKit.NSSliderCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsSliderCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSSliderCell.init(imageCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(imageCell:)"))]
    pub fn with_image_cell(main: MainThread, image: Option<&NsImage>) -> NsSliderCell {
        let _ = image;
        main.never()
    }

    /// `AppKit.NSSliderCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsSliderCell {
        let _ = coder;
        main.never()
    }
}

/// `AppKit.NSSlider.SliderType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSSlider.SliderType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSliderSliderType(pub usize);

impl NsSliderSliderType {
    /// `AppKit.NSSlider.SliderType.linear`.
    pub const LINEAR: NsSliderSliderType = NsSliderSliderType(0);

    /// `AppKit.NSSlider.SliderType.circular`.
    pub const CIRCULAR: NsSliderSliderType = NsSliderSliderType(1);
}

/// `AppKit.NSSlider.TickMarkPosition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSSlider.TickMarkPosition")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSliderTickMarkPosition(pub usize);

impl NsSliderTickMarkPosition {
    /// `AppKit.NSSlider.TickMarkPosition.below`.
    pub const BELOW: NsSliderTickMarkPosition = NsSliderTickMarkPosition(0);

    /// `AppKit.NSSlider.TickMarkPosition.above`.
    pub const ABOVE: NsSliderTickMarkPosition = NsSliderTickMarkPosition(1);
}

/// `AppKit.NSSliderTouchBarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSSliderTouchBarItem", main_actor)
)]
pub struct NsSliderTouchBarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsSliderTouchBarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsSliderTouchBarItem {
    /// The value as a `AppKit.NSTouchBarItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_touch_bar_item(&self) -> NsTouchBarItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSSliderTouchBarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSliderTouchBarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSliderTouchBarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsSliderTouchBarItem {
    /// `AppKit.NSSliderTouchBarItem.slider`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "slider"))]
    pub fn slider(&self) -> NsSlider {
        match self.absent {}
    }

    /// Sets `AppKit.NSSliderTouchBarItem.slider`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "slider", set))]
    pub fn set_slider(&self, value: &NsSlider) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSliderTouchBarItem.doubleValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "doubleValue"))]
    pub fn double_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSSliderTouchBarItem.doubleValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "doubleValue", set))]
    pub fn set_double_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSliderTouchBarItem.minimumSliderWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumSliderWidth"))]
    pub fn minimum_slider_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSSliderTouchBarItem.minimumSliderWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumSliderWidth", set))]
    pub fn set_minimum_slider_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSliderTouchBarItem.maximumSliderWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumSliderWidth"))]
    pub fn maximum_slider_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSSliderTouchBarItem.maximumSliderWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumSliderWidth", set))]
    pub fn set_maximum_slider_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSliderTouchBarItem.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label"))]
    pub fn label(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSliderTouchBarItem.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label", set))]
    pub fn set_label(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}
