// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UISearchTab`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISearchTab", main_actor)
)]
pub struct UiSearchTab {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSearchTab {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSearchTab {
    /// The value as a `UIKit.UITab`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_tab(&self) -> UiTab {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISearchTab`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSearchTab> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSearchTab) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSearchTab {
    /// `UIKit.UISearchTab.automaticallyActivatesSearch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "automaticallyActivatesSearch",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn automatically_activates_search(&self, since: SinceIos26_0Catalyst26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UISearchTab.automaticallyActivatesSearch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "automaticallyActivatesSearch",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_automatically_activates_search(&self, since: SinceIos26_0Catalyst26_0, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UISearchTab.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSearchTab {
        main.never()
    }
}
