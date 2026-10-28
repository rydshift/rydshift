// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UISearchResultsUpdating`, which a type conforms to through an adapter: `AnyUiSearchResultsUpdating::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UISearchResultsUpdating")
)]
pub trait UiSearchResultsUpdating: Sized + 'static {
    /// `UIKit.UISearchResultsUpdating.updateSearchResults(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "updateSearchResults(for:)")
    )]
    fn update_search_results_for(&self, main: MainThread, search_controller: UiSearchController);

    optional_requirement!("updateSearchResults(for:selecting:)" fn update_search_results_for_selecting(&self, main: MainThread, search_controller: UiSearchController, search_suggestion: AnyUiSearchSuggestion));
}

/// `any UIKit.UISearchSuggestion`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UISearchSuggestion", main_actor)
)]
pub struct AnyUiSearchSuggestion {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiSearchSuggestion {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiSearchSuggestion {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiSearchSuggestion) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UISearchSuggestionItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISearchSuggestionItem", main_actor)
)]
pub struct UiSearchSuggestionItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSearchSuggestionItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSearchSuggestionItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISearchSuggestionItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSearchSuggestionItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSearchSuggestionItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
