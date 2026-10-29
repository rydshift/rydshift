// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIPreviewInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPreviewInteraction", main_actor)
)]
pub struct UiPreviewInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPreviewInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPreviewInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPreviewInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPreviewInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPreviewInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPreviewInteraction {
    /// `UIKit.UIPreviewInteraction.init(view:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(view:)"))]
    pub fn with_view(main: MainThread, view: &UiView) -> UiPreviewInteraction {
        let _ = view;
        main.never()
    }

    /// `UIKit.UIPreviewInteraction.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIPreviewInteraction.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiPreviewInteractionDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPreviewInteraction.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiPreviewInteractionDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPreviewInteraction.cancel()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cancel()"))]
    pub fn cancel(&self) {
        match self.absent {}
    }

    /// `UIKit.UIPreviewInteraction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPreviewInteraction {
        main.never()
    }
}

/// `any UIKit.UIPreviewInteractionDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIPreviewInteractionDelegate", main_actor)
)]
pub struct AnyUiPreviewInteractionDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiPreviewInteractionDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiPreviewInteractionDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiPreviewInteractionDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
