// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `AppKit.NSStoryboard`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSStoryboard"))]
pub struct NsStoryboard {
    pub(crate) absent: Absent,
}

impl Clone for NsStoryboard {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsStoryboard {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSStoryboard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsStoryboard> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsStoryboard) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsStoryboard {
    /// `AppKit.NSStoryboard.main`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "main"))]
    pub fn main(platform: Platform) -> Option<NsStoryboard> {
        platform.never()
    }

    /// `AppKit.NSStoryboard.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsStoryboard {
        platform.never()
    }
}

/// `AppKit.NSStoryboardSegue`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSStoryboardSegue"))]
pub struct NsStoryboardSegue {
    pub(crate) absent: Absent,
}

impl Clone for NsStoryboardSegue {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsStoryboardSegue {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSStoryboardSegue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsStoryboardSegue> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsStoryboardSegue) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsStoryboardSegue {
    /// `AppKit.NSStoryboardSegue.perform()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "perform()"))]
    pub fn perform(&self) {
        match self.absent {}
    }

    /// `AppKit.NSStoryboardSegue.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsStoryboardSegue {
        platform.never()
    }
}
