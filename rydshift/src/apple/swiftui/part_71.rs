// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl<Value> KeyframeTimeline<Value> {
    /// `SwiftUI.KeyframeTimeline.duration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "duration"))]
    pub fn duration(&self) -> f64 {
        match self.absent {}
    }

    /// `SwiftUI.KeyframeTimeline.value(time:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "value(time:)"))]
    pub fn value_time(&self, time: f64) -> Value
    where
        Value: Copy,
    {
        let _ = time;
        match self.absent {}
    }

    /// `SwiftUI.KeyframeTimeline.value(progress:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "value(progress:)"))]
    pub fn value_progress(&self, progress: f64) -> Value
    where
        Value: Copy,
    {
        let _ = progress;
        match self.absent {}
    }
}

/// `SwiftUI.KeyframesBuilder`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.KeyframesBuilder"))]
pub struct KeyframesBuilder<Value> {
    pub(crate) absent: Absent,
    value: PhantomData<Value>,
}

impl<Value> Clone for KeyframesBuilder<Value> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.value;
        match self.absent {}
    }
}

/// `SwiftUI.Label`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Label"))]
pub struct Label<Title: View, Icon: View> {
    pub(crate) absent: Absent,
    title: PhantomData<Title>,
    icon: PhantomData<Icon>,
}

impl<Title: View, Icon: View> Clone for Label<Title, Icon> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.title, self.icon);
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Label` to `SwiftUI.View`.
impl<Title: View, Icon: View> View for Label<Title, Icon> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.title, self.icon);
        main.never::<SomeView>()
    }
}

impl<Title: View, Icon: View> Label<Title, Icon> {
    /// `SwiftUI.Label.init(title:icon:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(title:icon:)", builder = "title", builder = "icon")
    )]
    pub fn with_title_icon(platform: Platform, title: Title, icon: Icon) -> Label<Title, Icon> {
        let _ = (title, icon);
        platform.never()
    }
}

/// `SwiftUI.LabelStyleConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.LabelStyleConfiguration")
)]
pub struct LabelStyleConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for LabelStyleConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LabelStyleConfiguration {
    /// `SwiftUI.LabelStyleConfiguration.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> LabelStyleConfigurationTitle {
        match self.absent {}
    }

    /// `SwiftUI.LabelStyleConfiguration.icon`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "icon"))]
    pub fn icon(&self) -> LabelStyleConfigurationIcon {
        match self.absent {}
    }
}

/// `SwiftUI.LabelStyleConfiguration.Icon`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.LabelStyleConfiguration.Icon")
)]
pub struct LabelStyleConfigurationIcon {
    pub(crate) absent: Absent,
}

impl Clone for LabelStyleConfigurationIcon {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.LabelStyleConfiguration.Icon` to `SwiftUI.View`.
impl View for LabelStyleConfigurationIcon {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.LabelStyleConfiguration.Title`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.LabelStyleConfiguration.Title")
)]
pub struct LabelStyleConfigurationTitle {
    pub(crate) absent: Absent,
}

impl Clone for LabelStyleConfigurationTitle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.LabelStyleConfiguration.Title` to `SwiftUI.View`.
impl View for LabelStyleConfigurationTitle {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.LabeledContent`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.LabeledContent"))]
pub struct LabeledContent<Label, Content> {
    pub(crate) absent: Absent,
    label: PhantomData<Label>,
    content: PhantomData<Content>,
}

impl<Label, Content> Clone for LabeledContent<Label, Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.label, self.content);
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.LabeledContent` to `SwiftUI.View`.
impl<Label: View, Content: View> View for LabeledContent<Label, Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.label, self.content);
        main.never::<SomeView>()
    }
}

/// `SwiftUI.LabeledContentStyleConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.LabeledContentStyleConfiguration")
)]
pub struct LabeledContentStyleConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for LabeledContentStyleConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LabeledContentStyleConfiguration {
    /// `SwiftUI.LabeledContentStyleConfiguration.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label"))]
    pub fn label(&self) -> LabeledContentStyleConfigurationLabel {
        match self.absent {}
    }

    /// `SwiftUI.LabeledContentStyleConfiguration.content`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "content"))]
    pub fn content(&self) -> LabeledContentStyleConfigurationContent {
        match self.absent {}
    }
}
