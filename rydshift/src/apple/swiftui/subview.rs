// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.Subview`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Subview"))]
pub struct Subview {
    pub(crate) absent: Absent,
}

impl Clone for Subview {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Subview` to `SwiftUI.View`.
impl View for Subview {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

impl Subview {
    /// `SwiftUI.Subview.id`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "id"))]
    pub fn id(&self) -> SubviewId {
        match self.absent {}
    }

    /// `SwiftUI.Subview.containerValues`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "containerValues"))]
    pub fn container_values(&self) -> ContainerValues {
        match self.absent {}
    }
}

/// `SwiftUI.Subview.ID`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Subview.ID"))]
pub struct SubviewId {
    pub(crate) absent: Absent,
}

impl Clone for SubviewId {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SubviewId {
    /// `SwiftUI.Subview.ID.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.SubviewsCollection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SubviewsCollection")
)]
pub struct SubviewsCollection {
    pub(crate) absent: Absent,
}

impl Clone for SubviewsCollection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.SubviewsCollection` to `SwiftUI.View`.
impl View for SubviewsCollection {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

impl SubviewsCollection {
    /// `SwiftUI.SubviewsCollection.index(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(before:)"))]
    pub fn index_before(&self, i: isize) -> isize {
        let _ = i;
        match self.absent {}
    }

    /// `SwiftUI.SubviewsCollection.index(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(after:)"))]
    pub fn index_after(&self, i: isize) -> isize {
        let _ = i;
        match self.absent {}
    }

    /// `SwiftUI.SubviewsCollection.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get(&self, index: isize) -> Subview {
        let _ = index;
        match self.absent {}
    }

    /// `SwiftUI.SubviewsCollection.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.SubviewsCollection.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.SubviewsCollectionSlice`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SubviewsCollectionSlice")
)]
pub struct SubviewsCollectionSlice {
    pub(crate) absent: Absent,
}

impl Clone for SubviewsCollectionSlice {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.SubviewsCollectionSlice` to `SwiftUI.View`.
impl View for SubviewsCollectionSlice {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

impl SubviewsCollectionSlice {
    /// `SwiftUI.SubviewsCollectionSlice.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get(&self, index: isize) -> Subview {
        let _ = index;
        match self.absent {}
    }

    /// `SwiftUI.SubviewsCollectionSlice.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.SubviewsCollectionSlice.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.SwitchToggleStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SwitchToggleStyle")
)]
pub struct SwitchToggleStyle {
    pub(crate) absent: Absent,
}

impl Clone for SwitchToggleStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SwitchToggleStyle {
    /// `SwiftUI.SwitchToggleStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> SwitchToggleStyle {
        platform.never()
    }

    /// `SwiftUI.SwitchToggleStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &ToggleStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.SymbolEffectTransition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SymbolEffectTransition")
)]
pub struct SymbolEffectTransition {
    pub(crate) absent: Absent,
}

impl Clone for SymbolEffectTransition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
