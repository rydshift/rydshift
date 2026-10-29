// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSearchContainerViewController {
    /// `UIKit.UISearchContainerViewController.searchController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchController"))]
    pub fn search_controller(&self) -> UiSearchController {
        match self.absent {}
    }

    /// `UIKit.UISearchContainerViewController.init(searchController:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(searchController:)"))]
    pub fn with_search_controller(
        main: MainThread,
        search_controller: &UiSearchController,
    ) -> UiSearchContainerViewController {
        let _ = search_controller;
        main.never()
    }

    /// `UIKit.UISearchContainerViewController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiSearchContainerViewController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UISearchContainerViewController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(
        main: MainThread,
        coder: &NsCoder,
    ) -> Option<UiSearchContainerViewController> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UISearchContainerViewController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSearchContainerViewController {
        main.never()
    }
}

/// `UIKit.UISearchController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISearchController", main_actor)
)]
pub struct UiSearchController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSearchController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSearchController {
    /// The value as a `UIKit.UIViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view_controller(&self) -> UiViewController {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISearchController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSearchController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSearchController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSearchController {
    /// `UIKit.UISearchController.init(searchResultsController:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(searchResultsController:)")
    )]
    pub fn with_search_results_controller(
        main: MainThread,
        search_results_controller: Option<&UiViewController>,
    ) -> UiSearchController {
        let _ = search_results_controller;
        main.never()
    }

    /// `UIKit.UISearchController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiSearchController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UISearchController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiSearchController> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UISearchController.searchResultsUpdater`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchResultsUpdater"))]
    pub fn search_results_updater(&self) -> Option<AnyUiSearchResultsUpdating> {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchController.searchResultsUpdater`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchResultsUpdater", set))]
    pub fn set_search_results_updater(&self, value: Option<&AnyUiSearchResultsUpdating>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchController.isActive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isActive"))]
    pub fn is_active(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchController.isActive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isActive", set))]
    pub fn set_is_active(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiSearchControllerDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiSearchControllerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchController.obscuresBackgroundDuringPresentation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "obscuresBackgroundDuringPresentation")
    )]
    pub fn obscures_background_during_presentation(&self) -> bool {
        match self.absent {}
    }
}
