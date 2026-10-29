// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NavigationPath {
    /// `SwiftUI.NavigationPath.count`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count"))]
    pub fn count(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.NavigationPath.isEmpty`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEmpty"))]
    pub fn is_empty(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUI.NavigationPath.codable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "codable"))]
    pub fn codable(&self) -> Option<NavigationPathCodableRepresentation> {
        match self.absent {}
    }

    /// `SwiftUI.NavigationPath.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NavigationPath {
        platform.never()
    }

    /// `SwiftUI.NavigationPath.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_navigation_path_codable_representation(
        platform: Platform,
        codable: &NavigationPathCodableRepresentation,
    ) -> NavigationPath {
        let _ = codable;
        platform.never()
    }

    /// `SwiftUI.NavigationPath.removeLast(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeLast(_:)"))]
    pub fn remove_last(&mut self, k: isize) {
        let _ = k;
        match self.absent {}
    }
}

/// `SwiftUI.NavigationPath.CodableRepresentation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.NavigationPath.CodableRepresentation")
)]
pub struct NavigationPathCodableRepresentation {
    pub(crate) absent: Absent,
}

impl Clone for NavigationPathCodableRepresentation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.NavigationSplitView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.NavigationSplitView")
)]
pub struct NavigationSplitView<Sidebar: View, Content: View, Detail: View> {
    pub(crate) absent: Absent,
    sidebar: PhantomData<Sidebar>,
    content: PhantomData<Content>,
    detail: PhantomData<Detail>,
}

impl<Sidebar: View, Content: View, Detail: View> Clone
    for NavigationSplitView<Sidebar, Content, Detail>
{
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.sidebar, self.content, self.detail);
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.NavigationSplitView` to `SwiftUI.View`.
impl<Sidebar: View, Content: View, Detail: View> View
    for NavigationSplitView<Sidebar, Content, Detail>
{
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.sidebar, self.content, self.detail);
        main.never::<SomeView>()
    }
}

impl<Sidebar: View, Content: View, Detail: View> NavigationSplitView<Sidebar, Content, Detail> {
    /// `SwiftUI.NavigationSplitView.init(sidebar:content:detail:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(sidebar:content:detail:)",
            builder = "sidebar",
            builder = "content",
            builder = "detail"
        )
    )]
    pub fn with_sidebar_content_detail(
        platform: Platform,
        sidebar: Sidebar,
        content: Content,
        detail: Detail,
    ) -> NavigationSplitView<Sidebar, Content, Detail> {
        let _ = (sidebar, content, detail);
        platform.never()
    }

    /// `SwiftUI.NavigationSplitView.init(columnVisibility:sidebar:content:detail:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(columnVisibility:sidebar:content:detail:)",
            builder = "sidebar",
            builder = "content",
            builder = "detail"
        )
    )]
    pub fn with_column_visibility_sidebar_content_detail(
        platform: Platform,
        column_visibility: &Binding<NavigationSplitViewVisibility>,
        sidebar: Sidebar,
        content: Content,
        detail: Detail,
    ) -> NavigationSplitView<Sidebar, Content, Detail> {
        let _ = (column_visibility, sidebar, content, detail);
        platform.never()
    }

    /// `SwiftUI.NavigationSplitView.init(preferredCompactColumn:sidebar:content:detail:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(preferredCompactColumn:sidebar:content:detail:)",
            builder = "sidebar",
            builder = "content",
            builder = "detail"
        )
    )]
    pub fn with_preferred_compact_column_sidebar_content_detail(
        platform: Platform,
        preferred_compact_column: &Binding<NavigationSplitViewColumn>,
        sidebar: Sidebar,
        content: Content,
        detail: Detail,
    ) -> NavigationSplitView<Sidebar, Content, Detail> {
        let _ = (preferred_compact_column, sidebar, content, detail);
        platform.never()
    }

    /// `SwiftUI.NavigationSplitView.init(columnVisibility:preferredCompactColumn:sidebar:content:detail:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(columnVisibility:preferredCompactColumn:sidebar:content:detail:)",
            builder = "sidebar",
            builder = "content",
            builder = "detail"
        )
    )]
    pub fn with_column_visibility_preferred_compact_column_sidebar_content_detail(
        platform: Platform,
        column_visibility: &Binding<NavigationSplitViewVisibility>,
        preferred_compact_column: &Binding<NavigationSplitViewColumn>,
        sidebar: Sidebar,
        content: Content,
        detail: Detail,
    ) -> NavigationSplitView<Sidebar, Content, Detail> {
        let _ = (
            column_visibility,
            preferred_compact_column,
            sidebar,
            content,
            detail,
        );
        platform.never()
    }
}

/// `SwiftUI.NavigationSplitViewColumn`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.NavigationSplitViewColumn")
)]
pub struct NavigationSplitViewColumn {
    pub(crate) absent: Absent,
}

impl Clone for NavigationSplitViewColumn {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NavigationSplitViewColumn {
    /// `SwiftUI.NavigationSplitViewColumn.sidebar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sidebar"))]
    pub fn sidebar(platform: Platform) -> NavigationSplitViewColumn {
        platform.never()
    }

    /// `SwiftUI.NavigationSplitViewColumn.content`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "content"))]
    pub fn content(platform: Platform) -> NavigationSplitViewColumn {
        platform.never()
    }

    /// `SwiftUI.NavigationSplitViewColumn.detail`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "detail"))]
    pub fn detail(platform: Platform) -> NavigationSplitViewColumn {
        platform.never()
    }

    /// `SwiftUI.NavigationSplitViewColumn.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}
