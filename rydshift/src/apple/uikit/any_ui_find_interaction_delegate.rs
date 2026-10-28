// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UIFindInteractionDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIFindInteractionDelegate", main_actor)
)]
pub struct AnyUiFindInteractionDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiFindInteractionDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiFindInteractionDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiFindInteractionDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiFindInteractionDelegate {
    /// An object that conforms to `UIKit.UIFindInteractionDelegate` by `value`'s impl of `UiFindInteractionDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiFindInteractionDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiFindInteractionDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIFindInteractionDelegate`, which a type conforms to through an adapter: `AnyUiFindInteractionDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIFindInteractionDelegate")
)]
pub trait UiFindInteractionDelegate: Sized + 'static {
    optional_requirement!("findInteraction(_:didBegin:)" fn find_interaction_did_begin(&self, main: MainThread, interaction: UiFindInteraction, session: UiFindSession));
    optional_requirement!("findInteraction(_:didEnd:)" fn find_interaction_did_end(&self, main: MainThread, interaction: UiFindInteraction, session: UiFindSession));

    /// `UIKit.UIFindInteractionDelegate.findInteraction(_:sessionFor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "findInteraction(_:sessionFor:)")
    )]
    fn find_interaction_session_for(
        &self,
        main: MainThread,
        interaction: UiFindInteraction,
        view: UiView,
    ) -> Option<UiFindSession>;
}

/// `UIKit.UIFindSession`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIFindSession", main_actor)
)]
pub struct UiFindSession {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiFindSession {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiFindSession {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFindSession`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFindSession> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFindSession) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
    rydshift_tool::apple(raw = "UIKit.UIFindSession.SearchResultDisplayStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiFindSessionSearchResultDisplayStyle(pub isize);
