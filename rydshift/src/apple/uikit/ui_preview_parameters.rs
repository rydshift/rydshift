// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIPreviewParameters`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPreviewParameters", main_actor)
)]
pub struct UiPreviewParameters {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPreviewParameters {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPreviewParameters {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPreviewParameters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPreviewParameters> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPreviewParameters) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPreviewParameters {
    /// `UIKit.UIPreviewParameters.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPreviewParameters {
        main.never()
    }

    /// `UIKit.UIPreviewParameters.init(textLineRects:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textLineRects:)"))]
    pub fn with_text_line_rects(
        main: MainThread,
        text_line_rects: &[&NsValue],
    ) -> UiPreviewParameters {
        let _ = text_line_rects;
        main.never()
    }

    /// `UIKit.UIPreviewParameters.visiblePath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visiblePath"))]
    pub fn visible_path(&self) -> Option<UiBezierPath> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPreviewParameters.visiblePath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visiblePath", set))]
    pub fn set_visible_path(&self, value: Option<&UiBezierPath>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPreviewParameters.shadowPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowPath"))]
    pub fn shadow_path(&self) -> Option<UiBezierPath> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPreviewParameters.shadowPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowPath", set))]
    pub fn set_shadow_path(&self, value: Option<&UiBezierPath>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPreviewParameters.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPreviewParameters.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UIPreviewTarget`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPreviewTarget", main_actor)
)]
pub struct UiPreviewTarget {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPreviewTarget {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPreviewTarget {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPreviewTarget`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPreviewTarget> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPreviewTarget) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPreviewTarget {
    /// `UIKit.UIPreviewTarget.init(container:center:transform:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(container:center:transform:)")
    )]
    pub fn with_container_center_transform(
        main: MainThread,
        container: &UiView,
        center: CgPoint,
        transform: CgAffineTransform,
    ) -> UiPreviewTarget {
        let _ = (container, center, transform);
        main.never()
    }

    /// `UIKit.UIPreviewTarget.init(container:center:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(container:center:)"))]
    pub fn with_container_center(
        main: MainThread,
        container: &UiView,
        center: CgPoint,
    ) -> UiPreviewTarget {
        let _ = (container, center);
        main.never()
    }

    /// `UIKit.UIPreviewTarget.container`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "container"))]
    pub fn container(&self) -> UiView {
        match self.absent {}
    }

    /// `UIKit.UIPreviewTarget.center`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "center"))]
    pub fn center(&self) -> CgPoint {
        match self.absent {}
    }

    /// `UIKit.UIPreviewTarget.transform`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transform"))]
    pub fn transform(&self) -> CgAffineTransform {
        match self.absent {}
    }
}

/// `UIKit.UIPrintError`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIPrintError"))]
pub struct UiPrintError {
    pub(crate) absent: Absent,
}

impl Clone for UiPrintError {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
