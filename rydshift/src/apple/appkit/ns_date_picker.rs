// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSDatePicker`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSDatePicker", main_actor)
)]
pub struct NsDatePicker {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsDatePicker {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsDatePicker {
    /// The value as a `AppKit.NSControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_control(&self) -> NsControl {
        match self.absent {}
    }

    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSDatePicker`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDatePicker> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDatePicker) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsDatePicker {
    /// `AppKit.NSDatePicker.datePickerStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "datePickerStyle"))]
    pub fn date_picker_style(&self) -> NsDatePickerStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.datePickerStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "datePickerStyle", set))]
    pub fn set_date_picker_style(&self, value: NsDatePickerStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePicker.isBezeled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBezeled"))]
    pub fn is_bezeled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.isBezeled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBezeled", set))]
    pub fn set_is_bezeled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePicker.isBordered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBordered"))]
    pub fn is_bordered(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.isBordered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBordered", set))]
    pub fn set_is_bordered(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePicker.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground"))]
    pub fn draws_background(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground", set))]
    pub fn set_draws_background(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePicker.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }
}

impl NsDatePicker {
    /// `AppKit.NSDatePicker.textColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textColor"))]
    pub fn text_color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.textColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textColor", set))]
    pub fn set_text_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePicker.datePickerMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "datePickerMode"))]
    pub fn date_picker_mode(&self) -> NsDatePickerMode {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.datePickerMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "datePickerMode", set))]
    pub fn set_date_picker_mode(&self, value: NsDatePickerMode) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePicker.datePickerElements`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "datePickerElements"))]
    pub fn date_picker_elements(&self) -> NsDatePickerElementFlags {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.datePickerElements`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "datePickerElements", set))]
    pub fn set_date_picker_elements(&self, value: &NsDatePickerElementFlags) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePicker.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar"))]
    pub fn calendar(&self) -> Option<Calendar> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.calendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calendar", set))]
    pub fn set_calendar(&self, value: Option<&Calendar>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePicker.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale"))]
    pub fn locale(&self) -> Option<Locale> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.locale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "locale", set))]
    pub fn set_locale(&self, value: Option<&Locale>) {
        let _ = value;
        match self.absent {}
    }
}
