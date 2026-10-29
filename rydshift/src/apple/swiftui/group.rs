// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.Group`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Group"))]
pub struct Group<Content> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content> Clone for Group<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Group` to `SwiftUI.AccessibilityRotorContent`.
impl<Content: AccessibilityRotorContent> AccessibilityRotorContent for Group<Content> {
    fn body(&self, main: MainThread) -> impl AccessibilityRotorContent {
        let _ = (self.absent, self.content);
        main.never::<SomeAccessibilityRotorContent>()
    }
}

/// The platform's own conformance of `SwiftUI.Group` to `SwiftUI.View`.
impl<Content: View> View for Group<Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.content);
        main.never::<SomeView>()
    }
}

/// The platform's own conformance of `SwiftUI.Group` to `SwiftUI.Scene`.
impl<Content: Scene> Scene for Group<Content> {
    fn body(&self, main: MainThread) -> impl Scene {
        let _ = (self.absent, self.content);
        main.never::<SomeScene>()
    }
}

/// The platform's own conformance of `SwiftUI.Group` to `SwiftUI.Commands`.
impl<Content: Commands> Commands for Group<Content> {
    fn body(&self, main: MainThread) -> impl Commands {
        let _ = (self.absent, self.content);
        main.never::<SomeCommands>()
    }
}

/// `SwiftUI.GroupBox`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.GroupBox"))]
pub struct GroupBox<Label: View, Content: View> {
    pub(crate) absent: Absent,
    label: PhantomData<Label>,
    content: PhantomData<Content>,
}

impl<Label: View, Content: View> Clone for GroupBox<Label, Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.label, self.content);
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.GroupBox` to `SwiftUI.View`.
impl<Label: View, Content: View> View for GroupBox<Label, Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.label, self.content);
        main.never::<SomeView>()
    }
}

impl<Label: View, Content: View> GroupBox<Label, Content> {
    /// `SwiftUI.GroupBox.init(content:label:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(content:label:)",
            builder = "content",
            builder = "label"
        )
    )]
    pub fn with_content_label(
        platform: Platform,
        content: Content,
        label: Label,
    ) -> GroupBox<Label, Content> {
        let _ = (content, label);
        platform.never()
    }
}

/// `SwiftUI.GroupBoxStyleConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GroupBoxStyleConfiguration")
)]
pub struct GroupBoxStyleConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for GroupBoxStyleConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GroupBoxStyleConfiguration {
    /// `SwiftUI.GroupBoxStyleConfiguration.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label"))]
    pub fn label(&self) -> GroupBoxStyleConfigurationLabel {
        match self.absent {}
    }

    /// `SwiftUI.GroupBoxStyleConfiguration.content`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "content"))]
    pub fn content(&self) -> GroupBoxStyleConfigurationContent {
        match self.absent {}
    }
}

/// `SwiftUI.GroupBoxStyleConfiguration.Content`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GroupBoxStyleConfiguration.Content")
)]
pub struct GroupBoxStyleConfigurationContent {
    pub(crate) absent: Absent,
}

impl Clone for GroupBoxStyleConfigurationContent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.GroupBoxStyleConfiguration.Content` to `SwiftUI.View`.
impl View for GroupBoxStyleConfigurationContent {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.GroupBoxStyleConfiguration.Label`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GroupBoxStyleConfiguration.Label")
)]
pub struct GroupBoxStyleConfigurationLabel {
    pub(crate) absent: Absent,
}

impl Clone for GroupBoxStyleConfigurationLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.GroupBoxStyleConfiguration.Label` to `SwiftUI.View`.
impl View for GroupBoxStyleConfigurationLabel {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.GroupElementsOfContent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GroupElementsOfContent")
)]
pub struct GroupElementsOfContent<Subviews: View, Content: View> {
    pub(crate) absent: Absent,
    subviews: PhantomData<Subviews>,
    content: PhantomData<Content>,
}

impl<Subviews: View, Content: View> Clone for GroupElementsOfContent<Subviews, Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.subviews, self.content);
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.GroupElementsOfContent` to `SwiftUI.View`.
impl<Subviews: View, Content: View> View for GroupElementsOfContent<Subviews, Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.subviews, self.content);
        main.never::<SomeView>()
    }
}

/// `SwiftUI.GroupSectionsOfContent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.GroupSectionsOfContent")
)]
pub struct GroupSectionsOfContent<Sections: View, Content: View> {
    pub(crate) absent: Absent,
    sections: PhantomData<Sections>,
    content: PhantomData<Content>,
}

impl<Sections: View, Content: View> Clone for GroupSectionsOfContent<Sections, Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.sections, self.content);
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.GroupSectionsOfContent` to `SwiftUI.View`.
impl<Sections: View, Content: View> View for GroupSectionsOfContent<Sections, Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.sections, self.content);
        main.never::<SomeView>()
    }
}
