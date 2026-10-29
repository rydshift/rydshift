// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl SystemFormatStyleDateReference {
    /// `SwiftUI.SystemFormatStyle.DateReference.calendar(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "calendar(_:)"))]
    pub fn calendar(&self, calendar: &Calendar) -> SystemFormatStyleDateReference {
        let _ = calendar;
        match self.absent {}
    }

    /// `SwiftUI.SystemFormatStyle.DateReference.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, reference_date: &Date) -> AttributedString {
        let _ = reference_date;
        match self.absent {}
    }

    /// `SwiftUI.SystemFormatStyle.DateReference.locale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "locale(_:)"))]
    pub fn locale(&self, locale: &Locale) -> SystemFormatStyleDateReference {
        let _ = locale;
        match self.absent {}
    }

    /// `SwiftUI.SystemFormatStyle.DateReference.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.SystemFormatStyle.DateReference.discreteInput(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discreteInput(before:)"))]
    pub fn discrete_input_before(&self, reference_date: &Date) -> Option<Date> {
        let _ = reference_date;
        match self.absent {}
    }

    /// `SwiftUI.SystemFormatStyle.DateReference.discreteInput(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discreteInput(after:)"))]
    pub fn discrete_input_after(&self, reference_date: &Date) -> Option<Date> {
        let _ = reference_date;
        match self.absent {}
    }

    /// `SwiftUI.SystemFormatStyle.DateReference.input(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "input(before:)"))]
    pub fn input_before(&self, reference_date: &Date) -> Option<Date> {
        let _ = reference_date;
        match self.absent {}
    }

    /// `SwiftUI.SystemFormatStyle.DateReference.input(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "input(after:)"))]
    pub fn input_after(&self, reference_date: &Date) -> Option<Date> {
        let _ = reference_date;
        match self.absent {}
    }
}

/// `SwiftUI.SystemFormatStyle.Stopwatch`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SystemFormatStyle.Stopwatch")
)]
pub struct SystemFormatStyleStopwatch {
    pub(crate) absent: Absent,
}

impl Clone for SystemFormatStyleStopwatch {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SystemFormatStyleStopwatch {
    /// `SwiftUI.SystemFormatStyle.Stopwatch.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, input: &Date) -> AttributedString {
        let _ = input;
        match self.absent {}
    }

    /// `SwiftUI.SystemFormatStyle.Stopwatch.locale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "locale(_:)"))]
    pub fn locale(&self, locale: &Locale) -> SystemFormatStyleStopwatch {
        let _ = locale;
        match self.absent {}
    }

    /// `SwiftUI.SystemFormatStyle.Stopwatch.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.SystemFormatStyle.Stopwatch.discreteInput(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discreteInput(before:)"))]
    pub fn discrete_input_before(&self, input: &Date) -> Option<Date> {
        let _ = input;
        match self.absent {}
    }

    /// `SwiftUI.SystemFormatStyle.Stopwatch.discreteInput(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discreteInput(after:)"))]
    pub fn discrete_input_after(&self, input: &Date) -> Option<Date> {
        let _ = input;
        match self.absent {}
    }
}

/// `SwiftUI.SystemFormatStyle.Timer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SystemFormatStyle.Timer")
)]
pub struct SystemFormatStyleTimer {
    pub(crate) absent: Absent,
}

impl Clone for SystemFormatStyleTimer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SystemFormatStyleTimer {
    /// `SwiftUI.SystemFormatStyle.Timer.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, input: &Date) -> AttributedString {
        let _ = input;
        match self.absent {}
    }

    /// `SwiftUI.SystemFormatStyle.Timer.locale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "locale(_:)"))]
    pub fn locale(&self, locale: &Locale) -> SystemFormatStyleTimer {
        let _ = locale;
        match self.absent {}
    }

    /// `SwiftUI.SystemFormatStyle.Timer.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.SystemFormatStyle.Timer.discreteInput(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discreteInput(before:)"))]
    pub fn discrete_input_before(&self, input: &Date) -> Option<Date> {
        let _ = input;
        match self.absent {}
    }

    /// `SwiftUI.SystemFormatStyle.Timer.discreteInput(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discreteInput(after:)"))]
    pub fn discrete_input_after(&self, input: &Date) -> Option<Date> {
        let _ = input;
        match self.absent {}
    }
}

/// `SwiftUI.Tab`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Tab"))]
pub struct Tab<Value, Content, Label> {
    pub(crate) absent: Absent,
    value: PhantomData<Value>,
    content: PhantomData<Content>,
    label: PhantomData<Label>,
}

impl<Value, Content, Label> Clone for Tab<Value, Content, Label> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.value, self.content, self.label);
        match self.absent {}
    }
}

/// `SwiftUI.TabBarOnlyTabViewStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.TabBarOnlyTabViewStyle")
)]
pub struct TabBarOnlyTabViewStyle {
    pub(crate) absent: Absent,
}

impl Clone for TabBarOnlyTabViewStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TabBarOnlyTabViewStyle {
    /// `SwiftUI.TabBarOnlyTabViewStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> TabBarOnlyTabViewStyle {
        platform.never()
    }
}

/// `SwiftUI.TabBarPlacement`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.TabBarPlacement"))]
pub struct TabBarPlacement {
    pub(crate) absent: Absent,
}

impl Clone for TabBarPlacement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
