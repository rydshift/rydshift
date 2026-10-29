// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.DefaultWindowVisibilityToggleLabel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.DefaultWindowVisibilityToggleLabel",
        available = "macOS 15.0"
    )
)]
pub struct DefaultWindowVisibilityToggleLabel {
    pub(crate) absent: Absent,
}

impl Clone for DefaultWindowVisibilityToggleLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.DefaultWindowVisibilityToggleLabel` to `SwiftUI.View`.
impl View for DefaultWindowVisibilityToggleLabel {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.DialogSeverity`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.DialogSeverity"))]
pub struct DialogSeverity {
    pub(crate) absent: Absent,
}

impl Clone for DialogSeverity {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DialogSeverity {
    /// `SwiftUI.DialogSeverity.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> DialogSeverity {
        platform.never()
    }

    /// `SwiftUI.DialogSeverity.critical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "critical"))]
    pub fn critical(platform: Platform) -> DialogSeverity {
        platform.never()
    }

    /// `SwiftUI.DialogSeverity.standard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standard"))]
    pub fn standard(platform: Platform) -> DialogSeverity {
        platform.never()
    }
}

/// `SwiftUI.DisabledTextSelectability`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DisabledTextSelectability")
)]
pub struct DisabledTextSelectability {
    pub(crate) absent: Absent,
}

impl Clone for DisabledTextSelectability {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DisabledTextSelectability {
    /// `SwiftUI.DisabledTextSelectability.allowsSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "allowsSelection"))]
    pub fn allows_selection(platform: Platform) -> bool {
        platform.never()
    }
}

/// `SwiftUI.DisclosureGroup`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.DisclosureGroup"))]
pub struct DisclosureGroup<Label: View, Content: View> {
    pub(crate) absent: Absent,
    label: PhantomData<Label>,
    content: PhantomData<Content>,
}

impl<Label: View, Content: View> Clone for DisclosureGroup<Label, Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.label, self.content);
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.DisclosureGroup` to `SwiftUI.View`.
impl<Label: View, Content: View> View for DisclosureGroup<Label, Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.label, self.content);
        main.never::<SomeView>()
    }
}

impl<Label: View, Content: View> DisclosureGroup<Label, Content> {
    /// `SwiftUI.DisclosureGroup.init(content:label:)`.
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
    ) -> DisclosureGroup<Label, Content> {
        let _ = (content, label);
        platform.never()
    }

    /// `SwiftUI.DisclosureGroup.init(isExpanded:content:label:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(isExpanded:content:label:)",
            builder = "content",
            builder = "label"
        )
    )]
    pub fn with_is_expanded_content_label(
        platform: Platform,
        is_expanded: &Binding<bool>,
        content: Content,
        label: Label,
    ) -> DisclosureGroup<Label, Content> {
        let _ = (is_expanded, content, label);
        platform.never()
    }
}

/// `SwiftUI.DisclosureGroupStyleConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DisclosureGroupStyleConfiguration")
)]
pub struct DisclosureGroupStyleConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for DisclosureGroupStyleConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DisclosureGroupStyleConfiguration {
    /// `SwiftUI.DisclosureGroupStyleConfiguration.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label"))]
    pub fn label(&self) -> DisclosureGroupStyleConfigurationLabel {
        match self.absent {}
    }

    /// `SwiftUI.DisclosureGroupStyleConfiguration.content`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "content"))]
    pub fn content(&self) -> DisclosureGroupStyleConfigurationContent {
        match self.absent {}
    }

    /// Sets `SwiftUI.DisclosureGroupStyleConfiguration.isExpanded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isExpanded", set))]
    pub fn set_is_expanded(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUI.DisclosureGroupStyleConfiguration.Content`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DisclosureGroupStyleConfiguration.Content")
)]
pub struct DisclosureGroupStyleConfigurationContent {
    pub(crate) absent: Absent,
}

impl Clone for DisclosureGroupStyleConfigurationContent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.DisclosureGroupStyleConfiguration.Content` to `SwiftUI.View`.
impl View for DisclosureGroupStyleConfigurationContent {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}
