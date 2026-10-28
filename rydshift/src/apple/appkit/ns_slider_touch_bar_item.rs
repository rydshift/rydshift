// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsSliderTouchBarItem {
    /// `AppKit.NSSliderTouchBarItem.minimumValueAccessory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumValueAccessory"))]
    pub fn minimum_value_accessory(&self) -> Option<NsSliderAccessory> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSliderTouchBarItem.minimumValueAccessory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumValueAccessory", set)
    )]
    pub fn set_minimum_value_accessory(&self, value: Option<&NsSliderAccessory>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSliderTouchBarItem.maximumValueAccessory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumValueAccessory"))]
    pub fn maximum_value_accessory(&self) -> Option<NsSliderAccessory> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSliderTouchBarItem.maximumValueAccessory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumValueAccessory", set)
    )]
    pub fn set_maximum_value_accessory(&self, value: Option<&NsSliderAccessory>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSliderTouchBarItem.valueAccessoryWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "valueAccessoryWidth"))]
    pub fn value_accessory_width(&self) -> NsSliderAccessoryWidth {
        match self.absent {}
    }

    /// Sets `AppKit.NSSliderTouchBarItem.valueAccessoryWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "valueAccessoryWidth", set))]
    pub fn set_value_accessory_width(&self, value: &NsSliderAccessoryWidth) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSliderTouchBarItem.customizationLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customizationLabel"))]
    pub fn customization_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSliderTouchBarItem.customizationLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customizationLabel", set))]
    pub fn set_customization_label(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSliderTouchBarItem.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
    ) -> NsSliderTouchBarItem {
        let _ = identifier;
        main.never()
    }

    /// `AppKit.NSSliderTouchBarItem.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsSliderTouchBarItem> {
        let _ = coder;
        main.never()
    }
}

/// `AppKit.NSSound`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSSound"))]
pub struct NsSound {
    pub(crate) absent: Absent,
}

impl Clone for NsSound {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsSound {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSSound`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSound> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSound) -> bool {
        let _ = other;
        match self.absent {}
    }
}
