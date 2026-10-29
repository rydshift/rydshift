// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.Text.Scale`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Text.Scale"))]
pub struct TextScale {
    pub(crate) absent: Absent,
}

impl Clone for TextScale {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TextScale {
    /// `SwiftUI.Text.Scale.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> TextScale {
        platform.never()
    }

    /// `SwiftUI.Text.Scale.secondary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "secondary"))]
    pub fn secondary(platform: Platform) -> TextScale {
        platform.never()
    }

    /// `SwiftUI.Text.Scale.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.TextSelection`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.TextSelection"))]
pub struct TextSelection {
    pub(crate) absent: Absent,
}

impl Clone for TextSelection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TextSelection {
    /// `SwiftUI.TextSelection.affinity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "affinity"))]
    pub fn affinity(&self) -> TextSelectionAffinity {
        match self.absent {}
    }

    /// `SwiftUI.TextSelection.isInsertion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isInsertion"))]
    pub fn is_insertion(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUI.TextSelection.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.TextSelectionAffinity`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "SwiftUI.TextSelectionAffinity")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TextSelectionAffinity {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "upstream"))]
    Upstream,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "downstream"))]
    Downstream,
}

/// `SwiftUI.Text.TruncationMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.Text.TruncationMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TextTruncationMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "head"))]
    Head,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tail"))]
    Tail,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "middle"))]
    Middle,
}

/// `SwiftUI.TimeDataSource`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.TimeDataSource"))]
pub struct TimeDataSource<Value> {
    pub(crate) absent: Absent,
    value: PhantomData<Value>,
}

impl<Value> Clone for TimeDataSource<Value> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.value;
        match self.absent {}
    }
}

impl<Value> TimeDataSource<Value> {
    /// `SwiftUI.TimeDataSource.currentDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "currentDate"))]
    pub fn current_date(platform: Platform) -> TimeDataSource<Date> {
        platform.never()
    }
}

/// `SwiftUI.TimelineScheduleMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.TimelineScheduleMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TimelineScheduleMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "normal"))]
    Normal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "lowFrequency"))]
    LowFrequency,
}

/// `SwiftUI.TimelineView.Context.Cadence`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "SwiftUI.TimelineView.Context.Cadence")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TimelineViewContextCadence {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "live"))]
    Live,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "seconds"))]
    Seconds,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "minutes"))]
    Minutes,
}

/// `SwiftUI.TintShapeStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.TintShapeStyle"))]
pub struct TintShapeStyle {
    pub(crate) absent: Absent,
}

impl Clone for TintShapeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TintShapeStyle {
    /// `SwiftUI.TintShapeStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> TintShapeStyle {
        platform.never()
    }
}

/// `SwiftUI.TitleAndIconLabelStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.TitleAndIconLabelStyle")
)]
pub struct TitleAndIconLabelStyle {
    pub(crate) absent: Absent,
}

impl Clone for TitleAndIconLabelStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TitleAndIconLabelStyle {
    /// `SwiftUI.TitleAndIconLabelStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> TitleAndIconLabelStyle {
        platform.never()
    }

    /// `SwiftUI.TitleAndIconLabelStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(&self, main: MainThread, configuration: &LabelStyleConfiguration) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.TitleBarWindowStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.TitleBarWindowStyle", available = "macOS 15.0")
)]
pub struct TitleBarWindowStyle {
    pub(crate) absent: Absent,
}

impl Clone for TitleBarWindowStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
