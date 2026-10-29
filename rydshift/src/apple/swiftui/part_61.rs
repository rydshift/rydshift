// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl GraphicsContextShadowOptions {
    /// `SwiftUI.GraphicsContext.ShadowOptions.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> u32 {
        match self.absent {}
    }

    /// `SwiftUI.GraphicsContext.ShadowOptions.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: u32) -> GraphicsContextShadowOptions {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.ShadowOptions.shadowAbove`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shadowAbove"))]
    pub fn shadow_above(platform: Platform) -> GraphicsContextShadowOptions {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.ShadowOptions.shadowOnly`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shadowOnly"))]
    pub fn shadow_only(platform: Platform) -> GraphicsContextShadowOptions {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.ShadowOptions.invertsAlpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "invertsAlpha"))]
    pub fn inverts_alpha(platform: Platform) -> GraphicsContextShadowOptions {
        platform.never()
    }

    /// `SwiftUI.GraphicsContext.ShadowOptions.disablesGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "disablesGroup"))]
    pub fn disables_group(platform: Platform) -> GraphicsContextShadowOptions {
        platform.never()
    }
}

/// `SwiftUI.Grid`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Grid"))]
pub struct Grid<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for Grid<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Grid` to `SwiftUI.View`.
impl<Content: View> View for Grid<Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.content);
        main.never::<SomeView>()
    }
}

impl<Content: View> Grid<Content> {
    /// `SwiftUI.Grid.init(alignment:horizontalSpacing:verticalSpacing:content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(alignment:horizontalSpacing:verticalSpacing:content:)",
            builder = "content",
            measured = "horizontalSpacing",
            measured = "verticalSpacing"
        )
    )]
    pub fn with_alignment_horizontal_spacing_vertical_spacing_content(
        platform: Platform,
        alignment: &Alignment,
        horizontal_spacing: Option<f64>,
        vertical_spacing: Option<f64>,
        content: Content,
    ) -> Grid<Content> {
        let _ = (alignment, horizontal_spacing, vertical_spacing, content);
        platform.never()
    }
}

/// `SwiftUI.GridItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.GridItem"))]
pub struct GridItem {
    pub(crate) absent: Absent,
}

impl Clone for GridItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GridItem {
    /// `SwiftUI.GridItem.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> Option<Alignment> {
        match self.absent {}
    }

    /// Sets `SwiftUI.GridItem.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment", set))]
    pub fn set_alignment(&mut self, value: Option<&Alignment>) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUI.GridLayout`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.GridLayout"))]
pub struct GridLayout {
    pub(crate) absent: Absent,
}

impl Clone for GridLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl GridLayout {
    /// `SwiftUI.GridLayout.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> Alignment {
        match self.absent {}
    }

    /// Sets `SwiftUI.GridLayout.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment", set))]
    pub fn set_alignment(&mut self, value: &Alignment) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.GridLayout.init(alignment:horizontalSpacing:verticalSpacing:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(alignment:horizontalSpacing:verticalSpacing:)",
            measured = "horizontalSpacing",
            measured = "verticalSpacing"
        )
    )]
    pub fn with_alignment_horizontal_spacing_vertical_spacing(
        platform: Platform,
        alignment: &Alignment,
        horizontal_spacing: Option<f64>,
        vertical_spacing: Option<f64>,
    ) -> GridLayout {
        let _ = (alignment, horizontal_spacing, vertical_spacing);
        platform.never()
    }

    /// `SwiftUI.GridLayout.makeCache(subviews:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeCache(subviews:)"))]
    pub fn make_cache(&self, subviews: &LayoutSubviews) -> GridLayoutCache {
        let _ = subviews;
        match self.absent {}
    }
}

/// `SwiftUI.GridLayout.Cache`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.GridLayout.Cache"))]
pub struct GridLayoutCache {
    pub(crate) absent: Absent,
}

impl Clone for GridLayoutCache {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.GridRow`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.GridRow"))]
pub struct GridRow<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for GridRow<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.GridRow` to `SwiftUI.View`.
impl<Content: View> View for GridRow<Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.content);
        main.never::<SomeView>()
    }
}

impl<Content: View> GridRow<Content> {
    /// `SwiftUI.GridRow.init(alignment:content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(alignment:content:)", builder = "content")
    )]
    pub fn with_alignment_content(
        platform: Platform,
        alignment: Option<&VerticalAlignment>,
        content: Content,
    ) -> GridRow<Content> {
        let _ = (alignment, content);
        platform.never()
    }
}
