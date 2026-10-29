// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UISearchControllerDelegate`, which a type conforms to through an adapter: `AnyUiSearchControllerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UISearchControllerDelegate")
)]
pub trait UiSearchControllerDelegate: Sized + 'static {
    /// `UIKit.UISearchControllerDelegate.didDismissSearchController(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "didDismissSearchController(_:)")
    )]
    fn did_dismiss_search_controller(
        &self,
        main: MainThread,
        search_controller: UiSearchController,
    ) {
        let _ = search_controller;
        main.never()
    }

    /// `UIKit.UISearchControllerDelegate.didPresentSearchController(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "didPresentSearchController(_:)")
    )]
    fn did_present_search_controller(
        &self,
        main: MainThread,
        search_controller: UiSearchController,
    ) {
        let _ = search_controller;
        main.never()
    }

    /// `UIKit.UISearchControllerDelegate.presentSearchController(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "presentSearchController(_:)")
    )]
    fn present_search_controller(&self, main: MainThread, search_controller: UiSearchController) {
        let _ = search_controller;
        main.never()
    }

    /// `UIKit.UISearchControllerDelegate.searchController(_:didChangeFrom:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "searchController(_:didChangeFrom:)")
    )]
    fn search_controller_did_change_from(
        &self,
        main: MainThread,
        search_controller: UiSearchController,
        previous_placement: UiNavigationItemSearchBarPlacement,
    ) {
        let _ = (search_controller, previous_placement);
        main.never()
    }

    /// `UIKit.UISearchControllerDelegate.searchController(_:willChangeTo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "searchController(_:willChangeTo:)")
    )]
    fn search_controller_will_change_to(
        &self,
        main: MainThread,
        search_controller: UiSearchController,
        new_placement: UiNavigationItemSearchBarPlacement,
    ) {
        let _ = (search_controller, new_placement);
        main.never()
    }

    /// `UIKit.UISearchControllerDelegate.willDismissSearchController(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "willDismissSearchController(_:)")
    )]
    fn will_dismiss_search_controller(
        &self,
        main: MainThread,
        search_controller: UiSearchController,
    ) {
        let _ = search_controller;
        main.never()
    }

    /// `UIKit.UISearchControllerDelegate.willPresentSearchController(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "willPresentSearchController(_:)")
    )]
    fn will_present_search_controller(
        &self,
        main: MainThread,
        search_controller: UiSearchController,
    ) {
        let _ = search_controller;
        main.never()
    }
}

/// `UIKit.UISearchController.ScopeBarActivation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UISearchController.ScopeBarActivation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiSearchControllerScopeBarActivation(pub isize);

impl UiSearchControllerScopeBarActivation {
    /// `UIKit.UISearchController.ScopeBarActivation.automatic`.
    pub const AUTOMATIC: UiSearchControllerScopeBarActivation =
        UiSearchControllerScopeBarActivation(0);

    /// `UIKit.UISearchController.ScopeBarActivation.manual`.
    pub const MANUAL: UiSearchControllerScopeBarActivation =
        UiSearchControllerScopeBarActivation(1);

    /// `UIKit.UISearchController.ScopeBarActivation.onTextEntry`.
    pub const ON_TEXT_ENTRY: UiSearchControllerScopeBarActivation =
        UiSearchControllerScopeBarActivation(2);

    /// `UIKit.UISearchController.ScopeBarActivation.onSearchActivation`.
    pub const ON_SEARCH_ACTIVATION: UiSearchControllerScopeBarActivation =
        UiSearchControllerScopeBarActivation(3);
}

/// `any UIKit.UISearchDisplayDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UISearchDisplayDelegate", main_actor)
)]
pub struct AnyUiSearchDisplayDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiSearchDisplayDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiSearchDisplayDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiSearchDisplayDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiSearchDisplayDelegate {
    /// An object that conforms to `UIKit.UISearchDisplayDelegate` by `value`'s impl of `UiSearchDisplayDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiSearchDisplayDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiSearchDisplayDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UISearchDisplayDelegate`, which a type conforms to through an adapter: `AnyUiSearchDisplayDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UISearchDisplayDelegate")
)]
pub trait UiSearchDisplayDelegate: Sized + 'static {}

/// `any UIKit.UISearchResultsUpdating`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UISearchResultsUpdating", main_actor)
)]
pub struct AnyUiSearchResultsUpdating {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiSearchResultsUpdating {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiSearchResultsUpdating {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiSearchResultsUpdating) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiSearchResultsUpdating {
    /// An object that conforms to `UIKit.UISearchResultsUpdating` by `value`'s impl of `UiSearchResultsUpdating`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiSearchResultsUpdating>(
        main: MainThread,
        value: T,
    ) -> AnyUiSearchResultsUpdating {
        let _ = value;
        main.never()
    }
}
