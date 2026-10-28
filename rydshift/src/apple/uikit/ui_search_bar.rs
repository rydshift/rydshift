// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UISearchBar`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISearchBar", main_actor)
)]
pub struct UiSearchBar {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSearchBar {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSearchBar {
    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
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

    /// The value, where `object` is a `UIKit.UISearchBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSearchBar> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSearchBar) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSearchBar {
    /// `UIKit.UISearchBar.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSearchBar {
        main.never()
    }

    /// `UIKit.UISearchBar.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiSearchBar {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UISearchBar.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiSearchBar> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UISearchBar.barStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "barStyle"))]
    pub fn bar_style(&self) -> UiBarStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.barStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "barStyle", set))]
    pub fn set_bar_style(&self, value: UiBarStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text"))]
    pub fn text(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text", set))]
    pub fn set_text(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.prompt`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prompt"))]
    pub fn prompt(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.prompt`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prompt", set))]
    pub fn set_prompt(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.placeholder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "placeholder"))]
    pub fn placeholder(&self) -> Option<String> {
        match self.absent {}
    }
}

impl UiSearchBar {
    /// Sets `UIKit.UISearchBar.placeholder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "placeholder", set))]
    pub fn set_placeholder(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.showsBookmarkButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsBookmarkButton"))]
    pub fn shows_bookmark_button(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.showsBookmarkButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsBookmarkButton", set))]
    pub fn set_shows_bookmark_button(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.searchTextField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchTextField"))]
    pub fn search_text_field(&self) -> UiSearchTextField {
        match self.absent {}
    }

    /// `UIKit.UISearchBar.showsCancelButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsCancelButton"))]
    pub fn shows_cancel_button(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.showsCancelButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsCancelButton", set))]
    pub fn set_shows_cancel_button(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.showsSearchResultsButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsSearchResultsButton"))]
    pub fn shows_search_results_button(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.showsSearchResultsButton`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsSearchResultsButton", set)
    )]
    pub fn set_shows_search_results_button(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.isSearchResultsButtonSelected`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isSearchResultsButtonSelected")
    )]
    pub fn is_search_results_button_selected(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.isSearchResultsButtonSelected`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isSearchResultsButtonSelected", set)
    )]
    pub fn set_is_search_results_button_selected(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
