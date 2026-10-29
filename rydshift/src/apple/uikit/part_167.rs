// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiDatePicker {
    /// `UIKit.UIDatePicker.minimumDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumDate"))]
    pub fn minimum_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDatePicker.minimumDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumDate", set))]
    pub fn set_minimum_date(&self, value: Option<&Date>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDatePicker.maximumDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumDate"))]
    pub fn maximum_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDatePicker.maximumDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumDate", set))]
    pub fn set_maximum_date(&self, value: Option<&Date>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDatePicker.countDownDuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "countDownDuration"))]
    pub fn count_down_duration(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIDatePicker.countDownDuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "countDownDuration", set))]
    pub fn set_count_down_duration(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDatePicker.minuteInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minuteInterval"))]
    pub fn minute_interval(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UIDatePicker.minuteInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minuteInterval", set))]
    pub fn set_minute_interval(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDatePicker.setDate(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setDate(_:animated:)"))]
    pub fn set_date_animated(&self, date: &Date, animated: bool) {
        let _ = (date, animated);
        match self.absent {}
    }

    /// `UIKit.UIDatePicker.preferredDatePickerStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredDatePickerStyle"))]
    pub fn preferred_date_picker_style(&self) -> UiDatePickerStyle {
        match self.absent {}
    }
}

impl UiDatePicker {
    /// Sets `UIKit.UIDatePicker.preferredDatePickerStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredDatePickerStyle", set)
    )]
    pub fn set_preferred_date_picker_style(&self, value: UiDatePickerStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDatePicker.datePickerStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "datePickerStyle"))]
    pub fn date_picker_style(&self) -> UiDatePickerStyle {
        match self.absent {}
    }

    /// `UIKit.UIDatePicker.roundsToMinuteInterval`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "roundsToMinuteInterval"))]
    pub fn rounds_to_minute_interval(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIDatePicker.roundsToMinuteInterval`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "roundsToMinuteInterval", set)
    )]
    pub fn set_rounds_to_minute_interval(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDatePicker.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiDatePicker {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIDatePicker.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiDatePicker> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIDatePicker.init(frame:primaryAction:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:primaryAction:)"))]
    pub fn with_frame_primary_action(
        main: MainThread,
        frame: CgRect,
        primary_action: Option<&UiAction>,
    ) -> UiDatePicker {
        let _ = (frame, primary_action);
        main.never()
    }

    /// `UIKit.UIDatePicker.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiDatePicker {
        main.never()
    }
}

/// `UIKit.UIDatePicker.Mode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIDatePicker.Mode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiDatePickerMode(pub isize);

impl UiDatePickerMode {
    /// `UIKit.UIDatePicker.Mode.time`.
    pub const TIME: UiDatePickerMode = UiDatePickerMode(0);

    /// `UIKit.UIDatePicker.Mode.date`.
    pub const DATE: UiDatePickerMode = UiDatePickerMode(1);

    /// `UIKit.UIDatePicker.Mode.dateAndTime`.
    pub const DATE_AND_TIME: UiDatePickerMode = UiDatePickerMode(2);

    /// `UIKit.UIDatePicker.Mode.countDownTimer`.
    pub const COUNT_DOWN_TIMER: UiDatePickerMode = UiDatePickerMode(3);

    /// `UIKit.UIDatePicker.Mode.yearAndMonth`.
    pub const YEAR_AND_MONTH: UiDatePickerMode = UiDatePickerMode(4);
}

/// `UIKit.UIDatePickerStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIDatePickerStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiDatePickerStyle(pub isize);

impl UiDatePickerStyle {
    /// `UIKit.UIDatePickerStyle.automatic`.
    pub const AUTOMATIC: UiDatePickerStyle = UiDatePickerStyle(0);

    /// `UIKit.UIDatePickerStyle.wheels`.
    pub const WHEELS: UiDatePickerStyle = UiDatePickerStyle(1);

    /// `UIKit.UIDatePickerStyle.compact`.
    pub const COMPACT: UiDatePickerStyle = UiDatePickerStyle(2);

    /// `UIKit.UIDatePickerStyle.inline`.
    pub const INLINE: UiDatePickerStyle = UiDatePickerStyle(3);
}

/// `UIKit.UIDeferredMenuElement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDeferredMenuElement", main_actor)
)]
pub struct UiDeferredMenuElement {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDeferredMenuElement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDeferredMenuElement {
    /// The value as a `UIKit.UIMenuElement`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_menu_element(&self) -> UiMenuElement {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDeferredMenuElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDeferredMenuElement> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDeferredMenuElement) -> bool {
        let _ = other;
        match self.absent {}
    }
}
