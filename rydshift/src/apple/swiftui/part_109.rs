// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl SectionCollection {
    /// `SwiftUI.SectionCollection.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get(&self, index: isize) -> SectionConfiguration {
        let _ = index;
        match self.absent {}
    }

    /// `SwiftUI.SectionCollection.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.SectionCollection.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.SectionConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SectionConfiguration")
)]
pub struct SectionConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for SectionConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SectionConfiguration {
    /// `SwiftUI.SectionConfiguration.actions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "actions"))]
    pub fn actions(&self) -> SectionConfigurationActions {
        match self.absent {}
    }

    /// `SwiftUI.SectionConfiguration.id`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "id"))]
    pub fn id(&self) -> SectionConfigurationId {
        match self.absent {}
    }

    /// `SwiftUI.SectionConfiguration.containerValues`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "containerValues"))]
    pub fn container_values(&self) -> ContainerValues {
        match self.absent {}
    }

    /// `SwiftUI.SectionConfiguration.header`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "header"))]
    pub fn header(&self) -> SubviewsCollection {
        match self.absent {}
    }

    /// `SwiftUI.SectionConfiguration.footer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "footer"))]
    pub fn footer(&self) -> SubviewsCollection {
        match self.absent {}
    }

    /// `SwiftUI.SectionConfiguration.content`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "content"))]
    pub fn content(&self) -> SubviewsCollection {
        match self.absent {}
    }
}

/// `SwiftUI.SectionConfiguration.Actions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SectionConfiguration.Actions")
)]
pub struct SectionConfigurationActions {
    pub(crate) absent: Absent,
}

impl Clone for SectionConfigurationActions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.SectionConfiguration.Actions` to `SwiftUI.View`.
impl View for SectionConfigurationActions {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.SectionConfiguration.ID`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SectionConfiguration.ID")
)]
pub struct SectionConfigurationId {
    pub(crate) absent: Absent,
}

impl Clone for SectionConfigurationId {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SectionConfigurationId {
    /// `SwiftUI.SectionConfiguration.ID.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.SecureField`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.SecureField"))]
pub struct SecureField<Label: View> {
    pub(crate) absent: Absent,
    label: PhantomData<Label>,
}

impl<Label: View> Clone for SecureField<Label> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.label;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.SecureField` to `SwiftUI.View`.
impl<Label: View> View for SecureField<Label> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.label);
        main.never::<SomeView>()
    }
}

impl<Label: View> SecureField<Label> {
    /// `SwiftUI.SecureField.init(text:prompt:label:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(text:prompt:label:)", builder = "label")
    )]
    pub fn with_text_prompt_label(
        platform: Platform,
        text: &Binding<SwiftString>,
        prompt: Option<&Text>,
        label: Label,
    ) -> SecureField<Label> {
        let _ = (text, prompt, label);
        platform.never()
    }
}

/// `SwiftUI.SegmentedPickerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SegmentedPickerStyle")
)]
pub struct SegmentedPickerStyle {
    pub(crate) absent: Absent,
}

impl Clone for SegmentedPickerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SegmentedPickerStyle {
    /// `SwiftUI.SegmentedPickerStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> SegmentedPickerStyle {
        platform.never()
    }
}

/// `SwiftUI.SelectionShapeStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SelectionShapeStyle")
)]
pub struct SelectionShapeStyle {
    pub(crate) absent: Absent,
}

impl Clone for SelectionShapeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SelectionShapeStyle {
    /// `SwiftUI.SelectionShapeStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> SelectionShapeStyle {
        platform.never()
    }
}
