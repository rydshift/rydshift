// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.SearchSuggestionsPlacement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SearchSuggestionsPlacement")
)]
pub struct SearchSuggestionsPlacement {
    pub(crate) absent: Absent,
}

impl Clone for SearchSuggestionsPlacement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SearchSuggestionsPlacement {
    /// `SwiftUI.SearchSuggestionsPlacement.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> SearchSuggestionsPlacement {
        platform.never()
    }

    /// `SwiftUI.SearchSuggestionsPlacement.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "menu"))]
    pub fn menu(platform: Platform) -> SearchSuggestionsPlacement {
        platform.never()
    }

    /// `SwiftUI.SearchSuggestionsPlacement.content`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "content"))]
    pub fn content(platform: Platform) -> SearchSuggestionsPlacement {
        platform.never()
    }
}

/// `SwiftUI.SearchSuggestionsPlacement.Set`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SearchSuggestionsPlacement.Set")
)]
pub struct SearchSuggestionsPlacementSet {
    pub(crate) absent: Absent,
}

impl Clone for SearchSuggestionsPlacementSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SearchSuggestionsPlacementSet {
    /// `SwiftUI.SearchSuggestionsPlacement.Set.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> isize {
        match self.absent {}
    }

    /// Sets `SwiftUI.SearchSuggestionsPlacement.Set.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue", set))]
    pub fn set_raw_value(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.SearchSuggestionsPlacement.Set.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "menu"))]
    pub fn menu(platform: Platform) -> SearchSuggestionsPlacementSet {
        platform.never()
    }

    /// `SwiftUI.SearchSuggestionsPlacement.Set.content`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "content"))]
    pub fn content(platform: Platform) -> SearchSuggestionsPlacementSet {
        platform.never()
    }

    /// `SwiftUI.SearchSuggestionsPlacement.Set.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> SearchSuggestionsPlacementSet {
        let _ = raw_value;
        platform.never()
    }
}

/// `SwiftUI.SearchUnavailableContent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SearchUnavailableContent")
)]
pub struct SearchUnavailableContent {
    pub(crate) absent: Absent,
}

impl Clone for SearchUnavailableContent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.SearchUnavailableContent.Actions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SearchUnavailableContent.Actions")
)]
pub struct SearchUnavailableContentActions {
    pub(crate) absent: Absent,
}

impl Clone for SearchUnavailableContentActions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.SearchUnavailableContent.Actions` to `SwiftUI.View`.
impl View for SearchUnavailableContentActions {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.SearchUnavailableContent.Description`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SearchUnavailableContent.Description")
)]
pub struct SearchUnavailableContentDescription {
    pub(crate) absent: Absent,
}

impl Clone for SearchUnavailableContentDescription {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.SearchUnavailableContent.Description` to `SwiftUI.View`.
impl View for SearchUnavailableContentDescription {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.SearchUnavailableContent.Label`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SearchUnavailableContent.Label")
)]
pub struct SearchUnavailableContentLabel {
    pub(crate) absent: Absent,
}

impl Clone for SearchUnavailableContentLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.SearchUnavailableContent.Label` to `SwiftUI.View`.
impl View for SearchUnavailableContentLabel {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.Section`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Section"))]
pub struct Section<Parent, Content, Footer> {
    pub(crate) absent: Absent,
    parent: PhantomData<Parent>,
    content: PhantomData<Content>,
    footer: PhantomData<Footer>,
}

impl<Parent, Content, Footer> Clone for Section<Parent, Content, Footer> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.parent, self.content, self.footer);
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Section` to `SwiftUI.View`.
impl<Parent: View, Content: View, Footer: View> View for Section<Parent, Content, Footer> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.parent, self.content, self.footer);
        main.never::<SomeView>()
    }
}

/// `SwiftUI.SectionCollection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SectionCollection")
)]
pub struct SectionCollection {
    pub(crate) absent: Absent,
}

impl Clone for SectionCollection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
