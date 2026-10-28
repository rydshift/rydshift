// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsStepperCell {
    /// `AppKit.NSStepperCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsStepperCell {
        main.never()
    }

    /// `AppKit.NSStepperCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsStepperCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSStepperCell.init(imageCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(imageCell:)"))]
    pub fn with_image_cell(main: MainThread, image: Option<&NsImage>) -> NsStepperCell {
        let _ = image;
        main.never()
    }

    /// `AppKit.NSStepperCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsStepperCell {
        let _ = coder;
        main.never()
    }
}

/// `AppKit.NSStepperTouchBarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSStepperTouchBarItem", main_actor)
)]
pub struct NsStepperTouchBarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsStepperTouchBarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsStepperTouchBarItem {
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

    /// The value, where `object` is a `AppKit.NSStepperTouchBarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsStepperTouchBarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsStepperTouchBarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsStepperTouchBarItem {
    /// `AppKit.NSStepperTouchBarItem.init(identifier:formatter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:formatter:)"))]
    pub fn with_identifier_formatter(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
        formatter: &Formatter,
    ) -> NsStepperTouchBarItem {
        let _ = (identifier, formatter);
        main.never()
    }

    /// `AppKit.NSStepperTouchBarItem.init(identifier:drawingHandler:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(identifier:drawingHandler:)", callback = "main")
    )]
    pub fn with_identifier_drawing_handler(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
        drawing_handler: Box<dyn FnMut(CgRect, f64)>,
    ) -> NsStepperTouchBarItem {
        let _ = (identifier, drawing_handler);
        main.never()
    }

    /// `AppKit.NSStepperTouchBarItem.maxValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxValue"))]
    pub fn max_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSStepperTouchBarItem.maxValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxValue", set))]
    pub fn set_max_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSStepperTouchBarItem.minValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minValue"))]
    pub fn min_value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSStepperTouchBarItem.minValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minValue", set))]
    pub fn set_min_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSStepperTouchBarItem.increment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "increment"))]
    pub fn increment(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSStepperTouchBarItem.increment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "increment", set))]
    pub fn set_increment(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSStepperTouchBarItem.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "value"))]
    pub fn value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSStepperTouchBarItem.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "value", set))]
    pub fn set_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl NsStepperTouchBarItem {
    /// `AppKit.NSStepperTouchBarItem.customizationLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customizationLabel"))]
    pub fn customization_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSStepperTouchBarItem.customizationLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customizationLabel", set))]
    pub fn set_customization_label(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSStepperTouchBarItem.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
    ) -> NsStepperTouchBarItem {
        let _ = identifier;
        main.never()
    }

    /// `AppKit.NSStepperTouchBarItem.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsStepperTouchBarItem> {
        let _ = coder;
        main.never()
    }
}
