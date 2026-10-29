// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl EventModifiers {
    /// `SwiftUI.EventModifiers.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.EventModifiers.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> EventModifiers {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.EventModifiers.capsLock`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "capsLock"))]
    pub fn caps_lock(platform: Platform) -> EventModifiers {
        platform.never()
    }

    /// `SwiftUI.EventModifiers.shift`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shift"))]
    pub fn shift(platform: Platform) -> EventModifiers {
        platform.never()
    }

    /// `SwiftUI.EventModifiers.control`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "control"))]
    pub fn control(platform: Platform) -> EventModifiers {
        platform.never()
    }

    /// `SwiftUI.EventModifiers.option`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "option"))]
    pub fn option(platform: Platform) -> EventModifiers {
        platform.never()
    }

    /// `SwiftUI.EventModifiers.command`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "command"))]
    pub fn command(platform: Platform) -> EventModifiers {
        platform.never()
    }

    /// `SwiftUI.EventModifiers.numericPad`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "numericPad"))]
    pub fn numeric_pad(platform: Platform) -> EventModifiers {
        platform.never()
    }

    /// `SwiftUI.EventModifiers.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> EventModifiers {
        platform.never()
    }
}

/// `SwiftUI.EveryMinuteTimelineSchedule`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.EveryMinuteTimelineSchedule")
)]
pub struct EveryMinuteTimelineSchedule {
    pub(crate) absent: Absent,
}

impl Clone for EveryMinuteTimelineSchedule {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl EveryMinuteTimelineSchedule {
    /// `SwiftUI.EveryMinuteTimelineSchedule.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> EveryMinuteTimelineSchedule {
        platform.never()
    }

    /// `SwiftUI.EveryMinuteTimelineSchedule.entries(from:mode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "entries(from:mode:)"))]
    pub fn entries(
        &self,
        start_date: &Date,
        mode: TimelineScheduleMode,
    ) -> EveryMinuteTimelineScheduleEntries {
        let _ = (start_date, mode);
        match self.absent {}
    }
}

/// `SwiftUI.EveryMinuteTimelineSchedule.Entries`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.EveryMinuteTimelineSchedule.Entries")
)]
pub struct EveryMinuteTimelineScheduleEntries {
    pub(crate) absent: Absent,
}

impl Clone for EveryMinuteTimelineScheduleEntries {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl EveryMinuteTimelineScheduleEntries {
    /// `SwiftUI.EveryMinuteTimelineSchedule.Entries.next()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "next()"))]
    pub fn next_(&mut self) -> Option<Date> {
        match self.absent {}
    }
}

/// `SwiftUI.ExpandedWindowToolbarStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.ExpandedWindowToolbarStyle",
        available = "macOS 15.0"
    )
)]
pub struct ExpandedWindowToolbarStyle {
    pub(crate) absent: Absent,
}

impl Clone for ExpandedWindowToolbarStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ExpandedWindowToolbarStyle {
    /// `SwiftUI.ExpandedWindowToolbarStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> ExpandedWindowToolbarStyle {
        platform.never()
    }
}

/// `SwiftUI.FieldDatePickerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.FieldDatePickerStyle", available = "macOS 15.0")
)]
pub struct FieldDatePickerStyle {
    pub(crate) absent: Absent,
}

impl Clone for FieldDatePickerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl FieldDatePickerStyle {
    /// `SwiftUI.FieldDatePickerStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> FieldDatePickerStyle {
        platform.never()
    }

    /// `SwiftUI.FieldDatePickerStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "makeBody(configuration:)",
            main_actor,
            available = "macOS 15.0"
        )
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &DatePickerStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.FileDialogBrowserOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.FileDialogBrowserOptions")
)]
pub struct FileDialogBrowserOptions {
    pub(crate) absent: Absent,
}

impl Clone for FileDialogBrowserOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
