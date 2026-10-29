// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITargetedDragPreview`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITargetedDragPreview", main_actor)
)]
pub struct UiTargetedDragPreview {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTargetedDragPreview {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTargetedDragPreview {
    /// The value as a `UIKit.UITargetedPreview`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_targeted_preview(&self) -> UiTargetedPreview {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITargetedDragPreview`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTargetedDragPreview> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTargetedDragPreview) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTargetedDragPreview {
    /// `UIKit.UITargetedDragPreview.retargetedPreview(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "retargetedPreview(with:)"))]
    pub fn retargeted_preview(&self, new_target: &UiDragPreviewTarget) -> UiTargetedDragPreview {
        let _ = new_target;
        match self.absent {}
    }

    /// `UIKit.UITargetedDragPreview.init(for:target:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(for:target:)"))]
    pub fn with_for_target(
        main: MainThread,
        url: &Url,
        target: &UiDragPreviewTarget,
    ) -> UiTargetedDragPreview {
        let _ = (url, target);
        main.never()
    }

    /// `UIKit.UITargetedDragPreview.init(for:title:target:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(for:title:target:)"))]
    pub fn with_for_title_target(
        main: MainThread,
        url: &Url,
        title: Option<&str>,
        target: &UiDragPreviewTarget,
    ) -> UiTargetedDragPreview {
        let _ = (url, title, target);
        main.never()
    }

    /// `UIKit.UITargetedDragPreview.init(view:parameters:target:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(view:parameters:target:)"))]
    pub fn with_view_parameters_target(
        main: MainThread,
        view: &UiView,
        parameters: &UiPreviewParameters,
        target: &UiPreviewTarget,
    ) -> UiTargetedDragPreview {
        let _ = (view, parameters, target);
        main.never()
    }

    /// `UIKit.UITargetedDragPreview.init(view:parameters:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(view:parameters:)"))]
    pub fn with_view_parameters(
        main: MainThread,
        view: &UiView,
        parameters: &UiPreviewParameters,
    ) -> UiTargetedDragPreview {
        let _ = (view, parameters);
        main.never()
    }

    /// `UIKit.UITargetedDragPreview.init(view:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(view:)"))]
    pub fn with_view(main: MainThread, view: &UiView) -> UiTargetedDragPreview {
        let _ = view;
        main.never()
    }
}

/// `UIKit.UITargetedPreview`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITargetedPreview", main_actor)
)]
pub struct UiTargetedPreview {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTargetedPreview {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTargetedPreview {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITargetedPreview`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTargetedPreview> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTargetedPreview) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTargetedPreview {
    /// `UIKit.UITargetedPreview.init(view:parameters:target:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(view:parameters:target:)"))]
    pub fn with_view_parameters_target(
        main: MainThread,
        view: &UiView,
        parameters: &UiPreviewParameters,
        target: &UiPreviewTarget,
    ) -> UiTargetedPreview {
        let _ = (view, parameters, target);
        main.never()
    }

    /// `UIKit.UITargetedPreview.init(view:parameters:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(view:parameters:)"))]
    pub fn with_view_parameters(
        main: MainThread,
        view: &UiView,
        parameters: &UiPreviewParameters,
    ) -> UiTargetedPreview {
        let _ = (view, parameters);
        main.never()
    }

    /// `UIKit.UITargetedPreview.init(view:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(view:)"))]
    pub fn with_view(main: MainThread, view: &UiView) -> UiTargetedPreview {
        let _ = view;
        main.never()
    }

    /// `UIKit.UITargetedPreview.target`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "target"))]
    pub fn target(&self) -> UiPreviewTarget {
        match self.absent {}
    }

    /// `UIKit.UITargetedPreview.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> UiView {
        match self.absent {}
    }

    /// `UIKit.UITargetedPreview.parameters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parameters"))]
    pub fn parameters(&self) -> UiPreviewParameters {
        match self.absent {}
    }

    /// `UIKit.UITargetedPreview.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size"))]
    pub fn size(&self) -> CgSize {
        match self.absent {}
    }

    /// `UIKit.UITargetedPreview.retargetedPreview(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "retargetedPreview(with:)"))]
    pub fn retargeted_preview(&self, new_target: &UiPreviewTarget) -> UiTargetedPreview {
        let _ = new_target;
        match self.absent {}
    }
}

/// `UIKit.UITextAlternativeStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UITextAlternativeStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTextAlternativeStyle(pub isize);
