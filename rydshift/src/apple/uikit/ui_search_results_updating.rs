// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `UIKit.UISearchResultsUpdating.updateSearchResults(for:selecting:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "updateSearchResults(for:selecting:)")
    )]
    fn update_search_results_for_selecting(
        &self,
        main: MainThread,
        search_controller: UiSearchController,
        search_suggestion: AnyUiSearchSuggestion,
    ) {
        let _ = (search_controller, search_suggestion);
        main.never()
    }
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

impl UiSearchSuggestionItem {
    /// `UIKit.UISearchSuggestionItem.init(localizedSuggestion:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(localizedSuggestion:)"))]
    pub fn with_localized_suggestion(main: MainThread, suggestion: &str) -> UiSearchSuggestionItem {
        let _ = suggestion;
        main.never()
    }

    /// `UIKit.UISearchSuggestionItem.init(localizedSuggestion:localizedDescription:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(localizedSuggestion:localizedDescription:)")
    )]
    pub fn with_localized_suggestion_localized_description(
        main: MainThread,
        suggestion: &str,
        description: Option<&str>,
    ) -> UiSearchSuggestionItem {
        let _ = (suggestion, description);
        main.never()
    }

    /// `UIKit.UISearchSuggestionItem.init(localizedSuggestion:localizedDescription:iconImage:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(localizedSuggestion:localizedDescription:iconImage:)")
    )]
    pub fn with_localized_suggestion_localized_description_icon_image(
        main: MainThread,
        suggestion: &str,
        description: Option<&str>,
        icon_image: Option<&UiImage>,
    ) -> UiSearchSuggestionItem {
        let _ = (suggestion, description, icon_image);
        main.never()
    }

    /// `UIKit.UISearchSuggestionItem.init(localizedAttributedSuggestion:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(localizedAttributedSuggestion:)")
    )]
    pub fn with_localized_attributed_suggestion(
        main: MainThread,
        suggestion: &NsAttributedString,
    ) -> UiSearchSuggestionItem {
        let _ = suggestion;
        main.never()
    }

    /// `UIKit.UISearchSuggestionItem.init(localizedAttributedSuggestion:localizedDescription:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(localizedAttributedSuggestion:localizedDescription:)")
    )]
    pub fn with_localized_attributed_suggestion_localized_description(
        main: MainThread,
        suggestion: &NsAttributedString,
        description: Option<&str>,
    ) -> UiSearchSuggestionItem {
        let _ = (suggestion, description);
        main.never()
    }

    /// `UIKit.UISearchSuggestionItem.init(localizedAttributedSuggestion:localizedDescription:iconImage:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(localizedAttributedSuggestion:localizedDescription:iconImage:)"
        )
    )]
    pub fn with_localized_attributed_suggestion_localized_description_icon_image(
        main: MainThread,
        suggestion: &NsAttributedString,
        description: Option<&str>,
        icon_image: Option<&UiImage>,
    ) -> UiSearchSuggestionItem {
        let _ = (suggestion, description, icon_image);
        main.never()
    }

    /// `UIKit.UISearchSuggestionItem.localizedAttributedSuggestion`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "localizedAttributedSuggestion")
    )]
    pub fn localized_attributed_suggestion(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// `UIKit.UISearchSuggestionItem.localizedSuggestion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedSuggestion"))]
    pub fn localized_suggestion(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UISearchSuggestionItem.localizedDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedDescription"))]
    pub fn localized_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UISearchSuggestionItem.iconImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "iconImage"))]
    pub fn icon_image(&self) -> Option<UiImage> {
        match self.absent {}
    }
}

impl UiSearchSuggestionItem {
    /// `UIKit.UISearchSuggestionItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSearchSuggestionItem {
        main.never()
    }
}
