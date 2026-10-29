// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.PeriodicTimelineSchedule.Entries`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PeriodicTimelineSchedule.Entries")
)]
pub struct PeriodicTimelineScheduleEntries {
    pub(crate) absent: Absent,
}

impl Clone for PeriodicTimelineScheduleEntries {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PeriodicTimelineScheduleEntries {
    /// `SwiftUI.PeriodicTimelineSchedule.Entries.next()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "next()"))]
    pub fn next_(&mut self) -> Option<Date> {
        match self.absent {}
    }
}

/// `SwiftUI.PinnedScrollableViews`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PinnedScrollableViews")
)]
pub struct PinnedScrollableViews {
    pub(crate) absent: Absent,
}

impl Clone for PinnedScrollableViews {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PinnedScrollableViews {
    /// `SwiftUI.PinnedScrollableViews.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> u32 {
        match self.absent {}
    }

    /// `SwiftUI.PinnedScrollableViews.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: u32) -> PinnedScrollableViews {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.PinnedScrollableViews.sectionHeaders`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sectionHeaders"))]
    pub fn section_headers(platform: Platform) -> PinnedScrollableViews {
        platform.never()
    }

    /// `SwiftUI.PinnedScrollableViews.sectionFooters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sectionFooters"))]
    pub fn section_footers(platform: Platform) -> PinnedScrollableViews {
        platform.never()
    }
}

/// `SwiftUI.PlaceholderContentView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PlaceholderContentView")
)]
pub struct PlaceholderContentView<Value> {
    pub(crate) absent: Absent,
    value: PhantomData<Value>,
}

impl<Value> Clone for PlaceholderContentView<Value> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.value;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.PlaceholderContentView` to `SwiftUI.View`.
impl<Value> View for PlaceholderContentView<Value> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.value);
        main.never::<SomeView>()
    }
}

/// `SwiftUI.PlaceholderTextShapeStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PlaceholderTextShapeStyle")
)]
pub struct PlaceholderTextShapeStyle {
    pub(crate) absent: Absent,
}

impl Clone for PlaceholderTextShapeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PlaceholderTextShapeStyle {
    /// `SwiftUI.PlaceholderTextShapeStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> PlaceholderTextShapeStyle {
        platform.never()
    }
}

/// `SwiftUI.PlainButtonStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.PlainButtonStyle"))]
pub struct PlainButtonStyle {
    pub(crate) absent: Absent,
}

impl Clone for PlainButtonStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PlainButtonStyle {
    /// `SwiftUI.PlainButtonStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> PlainButtonStyle {
        platform.never()
    }

    /// `SwiftUI.PlainButtonStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &PrimitiveButtonStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.PlainListStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.PlainListStyle"))]
pub struct PlainListStyle {
    pub(crate) absent: Absent,
}

impl Clone for PlainListStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PlainListStyle {
    /// `SwiftUI.PlainListStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> PlainListStyle {
        platform.never()
    }
}

/// `SwiftUI.PlainTextEditorStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PlainTextEditorStyle")
)]
pub struct PlainTextEditorStyle {
    pub(crate) absent: Absent,
}

impl Clone for PlainTextEditorStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PlainTextEditorStyle {
    /// `SwiftUI.PlainTextEditorStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &TextEditorStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }

    /// `SwiftUI.PlainTextEditorStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> PlainTextEditorStyle {
        platform.never()
    }
}

/// `SwiftUI.PlainTextFieldStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PlainTextFieldStyle")
)]
pub struct PlainTextFieldStyle {
    pub(crate) absent: Absent,
}

impl Clone for PlainTextFieldStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
