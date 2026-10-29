// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.WritingToolsBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.WritingToolsBehavior")
)]
pub struct WritingToolsBehavior {
    pub(crate) absent: Absent,
}

impl Clone for WritingToolsBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl WritingToolsBehavior {
    /// `SwiftUI.WritingToolsBehavior.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> WritingToolsBehavior {
        platform.never()
    }

    /// `SwiftUI.WritingToolsBehavior.complete`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "complete"))]
    pub fn complete(platform: Platform) -> WritingToolsBehavior {
        platform.never()
    }

    /// `SwiftUI.WritingToolsBehavior.limited`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "limited"))]
    pub fn limited(platform: Platform) -> WritingToolsBehavior {
        platform.never()
    }

    /// `SwiftUI.WritingToolsBehavior.disabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "disabled"))]
    pub fn disabled(platform: Platform) -> WritingToolsBehavior {
        platform.never()
    }

    /// `SwiftUI.WritingToolsBehavior.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.ZStack`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ZStack"))]
pub struct ZStack<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for ZStack<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.ZStack` to `SwiftUI.View`.
impl<Content: View> View for ZStack<Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.content);
        main.never::<SomeView>()
    }
}

impl<Content: View> ZStack<Content> {
    /// `SwiftUI.ZStack.init(alignment:content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(alignment:content:)", builder = "content")
    )]
    pub fn with_alignment_content(
        platform: Platform,
        alignment: &Alignment,
        content: Content,
    ) -> ZStack<Content> {
        let _ = (alignment, content);
        platform.never()
    }
}

/// `SwiftUI.ZStackLayout`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ZStackLayout"))]
pub struct ZStackLayout {
    pub(crate) absent: Absent,
}

impl Clone for ZStackLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ZStackLayout {
    /// `SwiftUI.ZStackLayout.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> Alignment {
        match self.absent {}
    }

    /// Sets `SwiftUI.ZStackLayout.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment", set))]
    pub fn set_alignment(&mut self, value: &Alignment) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ZStackLayout.init(alignment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(alignment:)"))]
    pub fn with_alignment(platform: Platform, alignment: &Alignment) -> ZStackLayout {
        let _ = alignment;
        platform.never()
    }
}

/// `SwiftUI.ZoomNavigationTransition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.ZoomNavigationTransition",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct ZoomNavigationTransition {
    pub(crate) absent: Absent,
}

impl Clone for ZoomNavigationTransition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgPoint {
    /// `CoreFoundation.CGPoint.applying(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "applying(_:)", module = "SwiftUI")
    )]
    pub fn applying_projection_transform(
        &self,
        platform: Platform,
        m: &ProjectionTransform,
    ) -> CgPoint {
        let _ = m;
        platform.never()
    }
}
