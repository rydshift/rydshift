// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UISheetPresentationController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISheetPresentationController", main_actor)
)]
pub struct UiSheetPresentationController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSheetPresentationController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSheetPresentationController {
    /// The value as a `UIKit.UIPresentationController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_presentation_controller(&self) -> UiPresentationController {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISheetPresentationController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSheetPresentationController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSheetPresentationController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSheetPresentationController {
    /// `UIKit.UISheetPresentationController.sourceView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceView"))]
    pub fn source_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UISheetPresentationController.sourceView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceView", set))]
    pub fn set_source_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISheetPresentationController.prefersPageSizing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prefersPageSizing"))]
    pub fn prefers_page_sizing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISheetPresentationController.prefersPageSizing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prefersPageSizing", set))]
    pub fn set_prefers_page_sizing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISheetPresentationController.prefersEdgeAttachedInCompactHeight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prefersEdgeAttachedInCompactHeight")
    )]
    pub fn prefers_edge_attached_in_compact_height(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISheetPresentationController.prefersEdgeAttachedInCompactHeight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prefersEdgeAttachedInCompactHeight", set)
    )]
    pub fn set_prefers_edge_attached_in_compact_height(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISheetPresentationController.widthFollowsPreferredContentSizeWhenEdgeAttached`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "widthFollowsPreferredContentSizeWhenEdgeAttached")
    )]
    pub fn width_follows_preferred_content_size_when_edge_attached(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISheetPresentationController.widthFollowsPreferredContentSizeWhenEdgeAttached`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "widthFollowsPreferredContentSizeWhenEdgeAttached", set)
    )]
    pub fn set_width_follows_preferred_content_size_when_edge_attached(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISheetPresentationController.prefersGrabberVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prefersGrabberVisible"))]
    pub fn prefers_grabber_visible(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISheetPresentationController.prefersGrabberVisible`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prefersGrabberVisible", set)
    )]
    pub fn set_prefers_grabber_visible(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiSheetPresentationController {
    /// `UIKit.UISheetPresentationController.detents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "detents"))]
    pub fn detents(&self) -> Vec<UiSheetPresentationControllerDetent> {
        match self.absent {}
    }

    /// Sets `UIKit.UISheetPresentationController.detents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "detents", set))]
    pub fn set_detents(&self, value: &[&UiSheetPresentationControllerDetent]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISheetPresentationController.invalidateDetents()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidateDetents()"))]
    pub fn invalidate_detents(&self) {
        match self.absent {}
    }

    /// `UIKit.UISheetPresentationController.selectedDetentIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedDetentIdentifier"))]
    pub fn selected_detent_identifier(
        &self,
    ) -> Option<UiSheetPresentationControllerDetentIdentifier> {
        match self.absent {}
    }

    /// Sets `UIKit.UISheetPresentationController.selectedDetentIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectedDetentIdentifier", set)
    )]
    pub fn set_selected_detent_identifier(
        &self,
        value: Option<&UiSheetPresentationControllerDetentIdentifier>,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISheetPresentationController.largestUndimmedDetentIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "largestUndimmedDetentIdentifier")
    )]
    pub fn largest_undimmed_detent_identifier(
        &self,
    ) -> Option<UiSheetPresentationControllerDetentIdentifier> {
        match self.absent {}
    }

    /// Sets `UIKit.UISheetPresentationController.largestUndimmedDetentIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "largestUndimmedDetentIdentifier", set)
    )]
    pub fn set_largest_undimmed_detent_identifier(
        &self,
        value: Option<&UiSheetPresentationControllerDetentIdentifier>,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISheetPresentationController.prefersScrollingExpandsWhenScrolledToEdge`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prefersScrollingExpandsWhenScrolledToEdge")
    )]
    pub fn prefers_scrolling_expands_when_scrolled_to_edge(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISheetPresentationController.prefersScrollingExpandsWhenScrolledToEdge`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prefersScrollingExpandsWhenScrolledToEdge", set)
    )]
    pub fn set_prefers_scrolling_expands_when_scrolled_to_edge(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISheetPresentationController.animateChanges(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "animateChanges(_:)", callback = "during")
    )]
    pub fn animate_changes(&self, changes: Box<dyn FnMut()>) {
        let _ = changes;
        match self.absent {}
    }
}
