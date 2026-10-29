// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSearchBar {
    /// `UIKit.UISearchBar.allowsNumberPadPopover`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "allowsNumberPadPopover",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn allows_number_pad_popover(&self, since: SinceIos26_0Catalyst26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.allowsNumberPadPopover`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "allowsNumberPadPopover",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_allows_number_pad_popover(&self, since: SinceIos26_0Catalyst26_0, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }
}

/// `any UIKit.UISearchBarDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UISearchBarDelegate", main_actor)
)]
pub struct AnyUiSearchBarDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiSearchBarDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiSearchBarDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiSearchBarDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiSearchBarDelegate {
    /// An object that conforms to `UIKit.UISearchBarDelegate` by `value`'s impl of `UiSearchBarDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiSearchBarDelegate>(main: MainThread, value: T) -> AnyUiSearchBarDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UISearchBarDelegate`, which a type conforms to through an adapter: `AnyUiSearchBarDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "UIKit.UISearchBarDelegate"))]
pub trait UiSearchBarDelegate: Sized + 'static {
    /// `UIKit.UISearchBarDelegate.position(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "position(for:)"))]
    fn position(&self, main: MainThread, bar: AnyUiBarPositioning) -> UiBarPosition {
        let _ = bar;
        main.never()
    }

    /// `UIKit.UISearchBarDelegate.searchBarBookmarkButtonClicked(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "searchBarBookmarkButtonClicked(_:)")
    )]
    fn search_bar_bookmark_button_clicked(&self, main: MainThread, search_bar: UiSearchBar) {
        let _ = search_bar;
        main.never()
    }

    /// `UIKit.UISearchBarDelegate.searchBarCancelButtonClicked(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "searchBarCancelButtonClicked(_:)")
    )]
    fn search_bar_cancel_button_clicked(&self, main: MainThread, search_bar: UiSearchBar) {
        let _ = search_bar;
        main.never()
    }

    /// `UIKit.UISearchBarDelegate.searchBarResultsListButtonClicked(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "searchBarResultsListButtonClicked(_:)")
    )]
    fn search_bar_results_list_button_clicked(&self, main: MainThread, search_bar: UiSearchBar) {
        let _ = search_bar;
        main.never()
    }

    /// `UIKit.UISearchBarDelegate.searchBarSearchButtonClicked(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "searchBarSearchButtonClicked(_:)")
    )]
    fn search_bar_search_button_clicked(&self, main: MainThread, search_bar: UiSearchBar) {
        let _ = search_bar;
        main.never()
    }

    /// `UIKit.UISearchBarDelegate.searchBar(_:selectedScopeButtonIndexDidChange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "searchBar(_:selectedScopeButtonIndexDidChange:)")
    )]
    fn search_bar_selected_scope_button_index_did_change(
        &self,
        main: MainThread,
        search_bar: UiSearchBar,
        selected_scope: isize,
    ) {
        let _ = (search_bar, selected_scope);
        main.never()
    }

    /// `UIKit.UISearchBarDelegate.searchBarShouldBeginEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "searchBarShouldBeginEditing(_:)")
    )]
    fn search_bar_should_begin_editing(&self, main: MainThread, search_bar: UiSearchBar) -> bool {
        let _ = search_bar;
        main.never()
    }

    /// `UIKit.UISearchBarDelegate.searchBarShouldEndEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "searchBarShouldEndEditing(_:)")
    )]
    fn search_bar_should_end_editing(&self, main: MainThread, search_bar: UiSearchBar) -> bool {
        let _ = search_bar;
        main.never()
    }

    /// `UIKit.UISearchBarDelegate.searchBarTextDidBeginEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "searchBarTextDidBeginEditing(_:)")
    )]
    fn search_bar_text_did_begin_editing(&self, main: MainThread, search_bar: UiSearchBar) {
        let _ = search_bar;
        main.never()
    }

    /// `UIKit.UISearchBarDelegate.searchBar(_:textDidChange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "searchBar(_:textDidChange:)")
    )]
    fn search_bar_text_did_change(
        &self,
        main: MainThread,
        search_bar: UiSearchBar,
        search_text: String,
    ) {
        let _ = (search_bar, search_text);
        main.never()
    }

    /// `UIKit.UISearchBarDelegate.searchBarTextDidEndEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "searchBarTextDidEndEditing(_:)")
    )]
    fn search_bar_text_did_end_editing(&self, main: MainThread, search_bar: UiSearchBar) {
        let _ = search_bar;
        main.never()
    }
}

/// `UIKit.UISearchBar.Icon`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UISearchBar.Icon"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiSearchBarIcon(pub isize);

impl UiSearchBarIcon {
    /// `UIKit.UISearchBar.Icon.search`.
    pub const SEARCH: UiSearchBarIcon = UiSearchBarIcon(0);

    /// `UIKit.UISearchBar.Icon.clear`.
    pub const CLEAR: UiSearchBarIcon = UiSearchBarIcon(1);

    /// `UIKit.UISearchBar.Icon.bookmark`.
    pub const BOOKMARK: UiSearchBarIcon = UiSearchBarIcon(2);

    /// `UIKit.UISearchBar.Icon.resultsList`.
    pub const RESULTS_LIST: UiSearchBarIcon = UiSearchBarIcon(3);
}

/// `UIKit.UISearchBar.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UISearchBar.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiSearchBarStyle(pub usize);

impl UiSearchBarStyle {
    /// `UIKit.UISearchBar.Style.default`.
    pub const DEFAULT: UiSearchBarStyle = UiSearchBarStyle(0);

    /// `UIKit.UISearchBar.Style.prominent`.
    pub const PROMINENT: UiSearchBarStyle = UiSearchBarStyle(1);

    /// `UIKit.UISearchBar.Style.minimal`.
    pub const MINIMAL: UiSearchBarStyle = UiSearchBarStyle(2);
}
