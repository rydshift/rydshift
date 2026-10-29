// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl DocumentConfiguration {
    /// `SwiftUI.DocumentConfiguration.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable"))]
    pub fn is_editable(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUI.DocumentConfiguration.fileURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileURL"))]
    pub fn file_url(&self) -> Option<Url> {
        match self.absent {}
    }
}

/// `SwiftUI.DocumentGroup`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.DocumentGroup"))]
pub struct DocumentGroup<Document, Content: View> {
    pub(crate) absent: Absent,
    document: PhantomData<Document>,
    content: PhantomData<Content>,
}

impl<Document, Content: View> Clone for DocumentGroup<Document, Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.document, self.content);
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.DocumentGroup` to `SwiftUI.Scene`.
impl<Document, Content: View> Scene for DocumentGroup<Document, Content> {
    fn body(&self, main: MainThread) -> impl Scene {
        let _ = (self.absent, self.document, self.content);
        main.never::<SomeScene>()
    }
}

/// `SwiftUI.DocumentGroupLaunchScene`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.DocumentGroupLaunchScene",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct DocumentGroupLaunchScene<Actions: View> {
    pub(crate) absent: Absent,
    actions: PhantomData<Actions>,
}

impl<Actions: View> Clone for DocumentGroupLaunchScene<Actions> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.actions;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.DocumentGroupLaunchScene` to `SwiftUI.Scene`.
impl<Actions: View> Scene for DocumentGroupLaunchScene<Actions> {
    fn body(&self, main: MainThread) -> impl Scene {
        let _ = (self.absent, self.actions);
        main.never::<SomeScene>()
    }
}

/// `SwiftUI.DocumentLaunchGeometryProxy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.DocumentLaunchGeometryProxy",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct DocumentLaunchGeometryProxy {
    pub(crate) absent: Absent,
}

impl Clone for DocumentLaunchGeometryProxy {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DocumentLaunchGeometryProxy {
    /// `SwiftUI.DocumentLaunchGeometryProxy.frame`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "frame", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn frame(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `SwiftUI.DocumentLaunchGeometryProxy.frame`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "frame", set, available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn set_frame(&mut self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.DocumentLaunchGeometryProxy.titleViewFrame`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "titleViewFrame",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn title_view_frame(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `SwiftUI.DocumentLaunchGeometryProxy.titleViewFrame`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "titleViewFrame",
            set,
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn set_title_view_frame(&mut self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUI.DocumentLaunchView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DocumentLaunchView", available = "iOS 18.0")
)]
pub struct DocumentLaunchView<Actions: View, DocumentView: View> {
    pub(crate) absent: Absent,
    actions: PhantomData<Actions>,
    document_view: PhantomData<DocumentView>,
}

impl<Actions: View, DocumentView: View> Clone for DocumentLaunchView<Actions, DocumentView> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.actions, self.document_view);
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.DocumentLaunchView` to `SwiftUI.View`.
impl<Actions: View, DocumentView: View> View for DocumentLaunchView<Actions, DocumentView> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.actions, self.document_view);
        main.never::<SomeView>()
    }
}

/// `SwiftUI.DragGesture`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.DragGesture"))]
pub struct DragGesture {
    pub(crate) absent: Absent,
}

impl Clone for DragGesture {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DragGesture {
    /// `SwiftUI.DragGesture.minimumDistance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumDistance"))]
    pub fn minimum_distance(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.DragGesture.minimumDistance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumDistance", set))]
    pub fn set_minimum_distance(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUI.DragGesture.Value`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DragGesture.Value")
)]
pub struct DragGestureValue {
    pub(crate) absent: Absent,
}

impl Clone for DragGestureValue {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
