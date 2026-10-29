// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl ContentShapeKinds {
    /// `SwiftUI.ContentShapeKinds.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> isize {
        match self.absent {}
    }

    /// Sets `SwiftUI.ContentShapeKinds.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue", set))]
    pub fn set_raw_value(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ContentShapeKinds.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> ContentShapeKinds {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.ContentShapeKinds.interaction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "interaction"))]
    pub fn interaction(platform: Platform) -> ContentShapeKinds {
        platform.never()
    }

    /// `SwiftUI.ContentShapeKinds.dragPreview`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "dragPreview"))]
    pub fn drag_preview(platform: Platform) -> ContentShapeKinds {
        platform.never()
    }

    /// `SwiftUI.ContentShapeKinds.focusEffect`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "focusEffect", available = "macOS 15.0")
    )]
    pub fn focus_effect(platform: Platform) -> ContentShapeKinds {
        platform.never()
    }

    /// `SwiftUI.ContentShapeKinds.accessibility`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "accessibility"))]
    pub fn accessibility(platform: Platform) -> ContentShapeKinds {
        platform.never()
    }

    /// `SwiftUI.ContentShapeKinds.contextMenuPreview`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "contextMenuPreview",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn context_menu_preview(platform: Platform) -> ContentShapeKinds {
        platform.never()
    }

    /// `SwiftUI.ContentShapeKinds.hoverEffect`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "hoverEffect",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn hover_effect(platform: Platform) -> ContentShapeKinds {
        platform.never()
    }
}

/// `SwiftUI.ContentTransition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ContentTransition")
)]
pub struct ContentTransition {
    pub(crate) absent: Absent,
}

impl Clone for ContentTransition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ContentTransition {
    /// `SwiftUI.ContentTransition.symbolEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "symbolEffect"))]
    pub fn symbol_effect(platform: Platform) -> ContentTransition {
        platform.never()
    }

    /// `SwiftUI.ContentTransition.identity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "identity"))]
    pub fn identity(platform: Platform) -> ContentTransition {
        platform.never()
    }

    /// `SwiftUI.ContentTransition.opacity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "opacity"))]
    pub fn opacity(platform: Platform) -> ContentTransition {
        platform.never()
    }

    /// `SwiftUI.ContentTransition.interpolate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "interpolate"))]
    pub fn interpolate(platform: Platform) -> ContentTransition {
        platform.never()
    }

    /// `SwiftUI.ContentTransition.numericText(countsDown:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "numericText(countsDown:)")
    )]
    pub fn numeric_text_counts_down(platform: Platform, counts_down: bool) -> ContentTransition {
        let _ = counts_down;
        platform.never()
    }

    /// `SwiftUI.ContentTransition.numericText(value:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "numericText(value:)"))]
    pub fn numeric_text_value(platform: Platform, value: f64) -> ContentTransition {
        let _ = value;
        platform.never()
    }
}

/// `SwiftUI.ContentUnavailableView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ContentUnavailableView")
)]
pub struct ContentUnavailableView<Label: View, Description: View, Actions: View> {
    pub(crate) absent: Absent,
    label: PhantomData<Label>,
    description: PhantomData<Description>,
    actions: PhantomData<Actions>,
}

impl<Label: View, Description: View, Actions: View> Clone
    for ContentUnavailableView<Label, Description, Actions>
{
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.label, self.description, self.actions);
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.ContentUnavailableView` to `SwiftUI.View`.
impl<Label: View, Description: View, Actions: View> View
    for ContentUnavailableView<Label, Description, Actions>
{
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.label, self.description, self.actions);
        main.never::<SomeView>()
    }
}

impl<Label: View, Description: View, Actions: View>
    ContentUnavailableView<Label, Description, Actions>
{
    /// `SwiftUI.ContentUnavailableView.init(label:description:actions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(label:description:actions:)",
            builder = "label",
            builder = "description",
            builder = "actions"
        )
    )]
    pub fn with_label_description_actions(
        platform: Platform,
        label: Label,
        description: Description,
        actions: Actions,
    ) -> ContentUnavailableView<Label, Description, Actions> {
        let _ = (label, description, actions);
        platform.never()
    }
}

/// `SwiftUI.ControlGroup`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ControlGroup"))]
pub struct ControlGroup<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for ControlGroup<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.ControlGroup` to `SwiftUI.View`.
impl<Content: View> View for ControlGroup<Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.content);
        main.never::<SomeView>()
    }
}
