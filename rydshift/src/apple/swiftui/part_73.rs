// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl LayoutSubviews {
    /// `SwiftUI.LayoutSubviews.layoutDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutDirection"))]
    pub fn layout_direction(&self) -> LayoutDirection {
        match self.absent {}
    }

    /// Sets `SwiftUI.LayoutSubviews.layoutDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutDirection", set))]
    pub fn set_layout_direction(&mut self, value: LayoutDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.LayoutSubviews.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.LayoutSubviews.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.LayoutSubviews.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get(&self, index: isize) -> LayoutSubview {
        let _ = index;
        match self.absent {}
    }
}

/// `SwiftUI.LazyHGrid`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.LazyHGrid"))]
pub struct LazyHGrid<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for LazyHGrid<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.LazyHGrid` to `SwiftUI.View`.
impl<Content: View> View for LazyHGrid<Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.content);
        main.never::<SomeView>()
    }
}

impl<Content: View> LazyHGrid<Content> {
    /// `SwiftUI.LazyHGrid.init(rows:alignment:spacing:pinnedViews:content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(rows:alignment:spacing:pinnedViews:content:)",
            builder = "content",
            measured = "spacing"
        )
    )]
    pub fn with_rows_alignment_spacing_pinned_views_content(
        platform: Platform,
        rows: &[&GridItem],
        alignment: &VerticalAlignment,
        spacing: Option<f64>,
        pinned_views: &PinnedScrollableViews,
        content: Content,
    ) -> LazyHGrid<Content> {
        let _ = (rows, alignment, spacing, pinned_views, content);
        platform.never()
    }
}

/// `SwiftUI.LazyHStack`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.LazyHStack"))]
pub struct LazyHStack<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for LazyHStack<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.LazyHStack` to `SwiftUI.View`.
impl<Content: View> View for LazyHStack<Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.content);
        main.never::<SomeView>()
    }
}

impl<Content: View> LazyHStack<Content> {
    /// `SwiftUI.LazyHStack.init(alignment:spacing:pinnedViews:content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(alignment:spacing:pinnedViews:content:)",
            builder = "content",
            measured = "spacing"
        )
    )]
    pub fn with_alignment_spacing_pinned_views_content(
        platform: Platform,
        alignment: &VerticalAlignment,
        spacing: Option<f64>,
        pinned_views: &PinnedScrollableViews,
        content: Content,
    ) -> LazyHStack<Content> {
        let _ = (alignment, spacing, pinned_views, content);
        platform.never()
    }
}

/// `SwiftUI.LazyVGrid`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.LazyVGrid"))]
pub struct LazyVGrid<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for LazyVGrid<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.LazyVGrid` to `SwiftUI.View`.
impl<Content: View> View for LazyVGrid<Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.content);
        main.never::<SomeView>()
    }
}

impl<Content: View> LazyVGrid<Content> {
    /// `SwiftUI.LazyVGrid.init(columns:alignment:spacing:pinnedViews:content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(columns:alignment:spacing:pinnedViews:content:)",
            builder = "content",
            measured = "spacing"
        )
    )]
    pub fn with_columns_alignment_spacing_pinned_views_content(
        platform: Platform,
        columns: &[&GridItem],
        alignment: &HorizontalAlignment,
        spacing: Option<f64>,
        pinned_views: &PinnedScrollableViews,
        content: Content,
    ) -> LazyVGrid<Content> {
        let _ = (columns, alignment, spacing, pinned_views, content);
        platform.never()
    }
}

/// `SwiftUI.LazyVStack`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.LazyVStack"))]
pub struct LazyVStack<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for LazyVStack<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.LazyVStack` to `SwiftUI.View`.
impl<Content: View> View for LazyVStack<Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.content);
        main.never::<SomeView>()
    }
}

impl<Content: View> LazyVStack<Content> {
    /// `SwiftUI.LazyVStack.init(alignment:spacing:pinnedViews:content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(alignment:spacing:pinnedViews:content:)",
            builder = "content",
            measured = "spacing"
        )
    )]
    pub fn with_alignment_spacing_pinned_views_content(
        platform: Platform,
        alignment: &HorizontalAlignment,
        spacing: Option<f64>,
        pinned_views: &PinnedScrollableViews,
        content: Content,
    ) -> LazyVStack<Content> {
        let _ = (alignment, spacing, pinned_views, content);
        platform.never()
    }
}

/// `SwiftUI.LegibilityWeight`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.LegibilityWeight"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LegibilityWeight {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "regular"))]
    Regular,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bold"))]
    Bold,
}
