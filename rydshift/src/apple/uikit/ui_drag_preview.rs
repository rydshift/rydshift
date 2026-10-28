// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIDragPreview`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDragPreview", main_actor)
)]
pub struct UiDragPreview {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDragPreview {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDragPreview {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDragPreview`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDragPreview> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDragPreview) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiDragPreview {
    /// `UIKit.UIDragPreview.init(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(for:)"))]
    pub fn with_for(main: MainThread, url: &Url) -> UiDragPreview {
        let _ = url;
        main.never()
    }

    /// `UIKit.UIDragPreview.init(for:title:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(for:title:)"))]
    pub fn with_for_title(main: MainThread, url: &Url, title: Option<&str>) -> UiDragPreview {
        let _ = (url, title);
        main.never()
    }

    /// `UIKit.UIDragPreview.init(view:parameters:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(view:parameters:)"))]
    pub fn with_view_parameters(
        main: MainThread,
        view: &UiView,
        parameters: &UiDragPreviewParameters,
    ) -> UiDragPreview {
        let _ = (view, parameters);
        main.never()
    }

    /// `UIKit.UIDragPreview.init(view:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(view:)"))]
    pub fn with_view(main: MainThread, view: &UiView) -> UiDragPreview {
        let _ = view;
        main.never()
    }

    /// `UIKit.UIDragPreview.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> UiView {
        match self.absent {}
    }

    /// `UIKit.UIDragPreview.parameters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parameters"))]
    pub fn parameters(&self) -> UiDragPreviewParameters {
        match self.absent {}
    }
}

/// `UIKit.UIDragPreviewParameters`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDragPreviewParameters", main_actor)
)]
pub struct UiDragPreviewParameters {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDragPreviewParameters {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDragPreviewParameters {
    /// The value as a `UIKit.UIPreviewParameters`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_preview_parameters(&self) -> UiPreviewParameters {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDragPreviewParameters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDragPreviewParameters> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDragPreviewParameters) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiDragPreviewParameters {
    /// `UIKit.UIDragPreviewParameters.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiDragPreviewParameters {
        main.never()
    }

    /// `UIKit.UIDragPreviewParameters.init(textLineRects:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textLineRects:)"))]
    pub fn with_text_line_rects(
        main: MainThread,
        text_line_rects: &[&NsValue],
    ) -> UiDragPreviewParameters {
        let _ = text_line_rects;
        main.never()
    }
}

/// `UIKit.UIDragPreviewTarget`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDragPreviewTarget", main_actor)
)]
pub struct UiDragPreviewTarget {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDragPreviewTarget {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDragPreviewTarget {
    /// The value as a `UIKit.UIPreviewTarget`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_preview_target(&self) -> UiPreviewTarget {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDragPreviewTarget`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDragPreviewTarget> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDragPreviewTarget) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiDragPreviewTarget {
    /// `UIKit.UIDragPreviewTarget.init(container:center:transform:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(container:center:transform:)")
    )]
    pub fn with_container_center_transform(
        main: MainThread,
        container: &UiView,
        center: CgPoint,
        transform: CgAffineTransform,
    ) -> UiDragPreviewTarget {
        let _ = (container, center, transform);
        main.never()
    }

    /// `UIKit.UIDragPreviewTarget.init(container:center:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(container:center:)"))]
    pub fn with_container_center(
        main: MainThread,
        container: &UiView,
        center: CgPoint,
    ) -> UiDragPreviewTarget {
        let _ = (container, center);
        main.never()
    }
}
