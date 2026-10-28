// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiFindSession {
    /// `UIKit.UIFindSession.resultCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resultCount"))]
    pub fn result_count(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIFindSession.highlightedResultIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "highlightedResultIndex"))]
    pub fn highlighted_result_index(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIFindSession.searchResultDisplayStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchResultDisplayStyle"))]
    pub fn search_result_display_style(&self) -> UiFindSessionSearchResultDisplayStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UIFindSession.searchResultDisplayStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "searchResultDisplayStyle", set)
    )]
    pub fn set_search_result_display_style(&self, value: UiFindSessionSearchResultDisplayStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFindSession.supportsReplacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supportsReplacement"))]
    pub fn supports_replacement(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIFindSession.allowsReplacementForCurrentlyHighlightedResult`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsReplacementForCurrentlyHighlightedResult")
    )]
    pub fn allows_replacement_for_currently_highlighted_result(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIFindSession.performSearch(query:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "performSearch(query:options:)")
    )]
    pub fn perform_search(&self, query: &str, options: Option<&UiTextSearchOptions>) {
        let _ = (query, options);
        match self.absent {}
    }

    /// `UIKit.UIFindSession.performSingleReplacement(query:replacementString:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "performSingleReplacement(query:replacementString:options:)"
        )
    )]
    pub fn perform_single_replacement(
        &self,
        search_query: &str,
        replacement_string: &str,
        options: Option<&UiTextSearchOptions>,
    ) {
        let _ = (search_query, replacement_string, options);
        match self.absent {}
    }

    /// `UIKit.UIFindSession.replaceAll(searchQuery:replacementString:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "replaceAll(searchQuery:replacementString:options:)")
    )]
    pub fn replace_all(
        &self,
        search_query: &str,
        replacement_string: &str,
        options: Option<&UiTextSearchOptions>,
    ) {
        let _ = (search_query, replacement_string, options);
        match self.absent {}
    }

    /// `UIKit.UIFindSession.highlightNextResult(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "highlightNextResult(in:)"))]
    pub fn highlight_next_result(&self, direction: UiTextStorageDirection) {
        let _ = direction;
        match self.absent {}
    }
}

impl UiFindSession {
    /// `UIKit.UIFindSession.invalidateFoundResults()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidateFoundResults()"))]
    pub fn invalidate_found_results(&self) {
        match self.absent {}
    }

    /// `UIKit.UIFindSession.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiFindSession {
        main.never()
    }
}

/// `UIKit.UIFindSession.SearchResultDisplayStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIFindSession.SearchResultDisplayStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiFindSessionSearchResultDisplayStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "currentAndTotal"))]
    CurrentAndTotal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "total"))]
    Total,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
}

/// `UIKit.UIFloatRange`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIFloatRange"))]
pub struct UiFloatRange {
    pub(crate) absent: Absent,
}

impl Clone for UiFloatRange {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiFloatRange {
    /// `UIKit.UIFloatRange.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiFloatRange {
        platform.never()
    }

    /// `UIKit.UIFloatRange.minimum`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimum"))]
    pub fn minimum(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIFloatRange.minimum`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimum", set))]
    pub fn set_minimum(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFloatRange.maximum`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximum"))]
    pub fn maximum(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIFloatRange.maximum`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximum", set))]
    pub fn set_maximum(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFloatRange.zero`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zero"))]
    pub fn zero(platform: Platform) -> UiFloatRange {
        platform.never()
    }

    /// `UIKit.UIFloatRange.infinite`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "infinite"))]
    pub fn infinite(platform: Platform) -> UiFloatRange {
        platform.never()
    }

    /// `UIKit.UIFloatRange.isInfinite`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isInfinite"))]
    pub fn is_infinite(&self) -> bool {
        match self.absent {}
    }
}
