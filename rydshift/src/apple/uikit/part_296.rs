// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPopoverPresentationController {
    /// `UIKit.UIPopoverPresentationController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiPopoverPresentationControllerDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPopoverPresentationController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiPopoverPresentationControllerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPopoverPresentationController.permittedArrowDirections`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "permittedArrowDirections"))]
    pub fn permitted_arrow_directions(&self) -> UiPopoverArrowDirection {
        match self.absent {}
    }

    /// Sets `UIKit.UIPopoverPresentationController.permittedArrowDirections`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "permittedArrowDirections", set)
    )]
    pub fn set_permitted_arrow_directions(&self, value: UiPopoverArrowDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPopoverPresentationController.sourceView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceView"))]
    pub fn source_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPopoverPresentationController.sourceView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceView", set))]
    pub fn set_source_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPopoverPresentationController.sourceRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceRect"))]
    pub fn source_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `UIKit.UIPopoverPresentationController.sourceRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceRect", set))]
    pub fn set_source_rect(&self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPopoverPresentationController.canOverlapSourceViewRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canOverlapSourceViewRect"))]
    pub fn can_overlap_source_view_rect(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIPopoverPresentationController.canOverlapSourceViewRect`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "canOverlapSourceViewRect", set)
    )]
    pub fn set_can_overlap_source_view_rect(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiPopoverPresentationController {
    /// `UIKit.UIPopoverPresentationController.sourceItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceItem"))]
    pub fn source_item(&self) -> Option<AnyUiPopoverPresentationControllerSourceItem> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPopoverPresentationController.sourceItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceItem", set))]
    pub fn set_source_item(&self, value: Option<&AnyUiPopoverPresentationControllerSourceItem>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPopoverPresentationController.arrowDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arrowDirection"))]
    pub fn arrow_direction(&self) -> UiPopoverArrowDirection {
        match self.absent {}
    }

    /// `UIKit.UIPopoverPresentationController.passthroughViews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "passthroughViews"))]
    pub fn passthrough_views(&self) -> Option<Vec<UiView>> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPopoverPresentationController.passthroughViews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "passthroughViews", set))]
    pub fn set_passthrough_views(&self, value: Option<&[&UiView]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPopoverPresentationController.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPopoverPresentationController.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPopoverPresentationController.popoverLayoutMargins`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "popoverLayoutMargins"))]
    pub fn popover_layout_margins(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UIPopoverPresentationController.popoverLayoutMargins`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "popoverLayoutMargins", set))]
    pub fn set_popover_layout_margins(&self, value: UiEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPopoverPresentationController.adaptiveSheetPresentationController`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "adaptiveSheetPresentationController")
    )]
    pub fn adaptive_sheet_presentation_controller(&self) -> UiSheetPresentationController {
        match self.absent {}
    }
}

impl UiPopoverPresentationController {
    /// `UIKit.UIPopoverPresentationController.init(presentedViewController:presenting:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(presentedViewController:presenting:)")
    )]
    pub fn with_presented_view_controller_presenting(
        main: MainThread,
        presented_view_controller: &UiViewController,
        presenting_view_controller: Option<&UiViewController>,
    ) -> UiPopoverPresentationController {
        let _ = (presented_view_controller, presenting_view_controller);
        main.never()
    }

    /// `UIKit.UIPopoverPresentationController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPopoverPresentationController {
        main.never()
    }
}

/// `any UIKit.UIPopoverPresentationControllerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIPopoverPresentationControllerDelegate", main_actor)
)]
pub struct AnyUiPopoverPresentationControllerDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiPopoverPresentationControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiPopoverPresentationControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiPopoverPresentationControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiPopoverPresentationControllerDelegate {
    /// An object that conforms to `UIKit.UIPopoverPresentationControllerDelegate` by `value`'s impl of `UiPopoverPresentationControllerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiPopoverPresentationControllerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiPopoverPresentationControllerDelegate {
        let _ = value;
        main.never()
    }
}
