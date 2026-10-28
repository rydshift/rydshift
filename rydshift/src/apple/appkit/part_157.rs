// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDatePicker {
    /// `AppKit.NSDatePicker.presentsCalendarOverlay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentsCalendarOverlay"))]
    pub fn presents_calendar_overlay(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.presentsCalendarOverlay`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "presentsCalendarOverlay", set)
    )]
    pub fn set_presents_calendar_overlay(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePicker.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsDatePickerCellDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePicker.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsDatePickerCellDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePicker.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsDatePicker {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSDatePicker.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsDatePicker> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSDatePicker.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsDatePicker {
        main.never()
    }
}

/// `AppKit.NSDatePickerCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSDatePickerCell", main_actor)
)]
pub struct NsDatePickerCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsDatePickerCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsDatePickerCell {
    /// The value as a `AppKit.NSActionCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_action_cell(&self) -> NsActionCell {
        match self.absent {}
    }

    /// The value as a `AppKit.NSCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_cell(&self) -> NsCell {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSDatePickerCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDatePickerCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDatePickerCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsDatePickerCell {
    /// `AppKit.NSDatePickerCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsDatePickerCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSDatePickerCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsDatePickerCell {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSDatePickerCell.datePickerStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "datePickerStyle"))]
    pub fn date_picker_style(&self) -> NsDatePickerStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePickerCell.datePickerStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "datePickerStyle", set))]
    pub fn set_date_picker_style(&self, value: NsDatePickerStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePickerCell.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground"))]
    pub fn draws_background(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePickerCell.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground", set))]
    pub fn set_draws_background(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePickerCell.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePickerCell.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDatePickerCell.textColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textColor"))]
    pub fn text_color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSDatePickerCell.textColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textColor", set))]
    pub fn set_text_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }
}
