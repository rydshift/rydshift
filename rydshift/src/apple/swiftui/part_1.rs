// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AccessibilityCustomContentKey {
    /// `SwiftUICore.AccessibilityCustomContentKey.init(_:id:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:id:)"))]
    pub fn with_id_text(
        platform: Platform,
        label: &Text,
        id: &str,
    ) -> AccessibilityCustomContentKey {
        let _ = (label, id);
        platform.never()
    }

    /// `SwiftUICore.AccessibilityCustomContentKey.init(_:id:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:id:)"))]
    pub fn with_id_localized_string_key(
        platform: Platform,
        label_key: &LocalizedStringKey,
        id: &str,
    ) -> AccessibilityCustomContentKey {
        let _ = (label_key, id);
        platform.never()
    }

    /// `SwiftUICore.AccessibilityCustomContentKey.init(_:id:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:id:)"))]
    pub fn with_id_localized_string_resource(
        platform: Platform,
        label: &LocalizedStringResource,
        id: &str,
    ) -> AccessibilityCustomContentKey {
        let _ = (label, id);
        platform.never()
    }

    /// `SwiftUICore.AccessibilityCustomContentKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_localized_string_key(
        platform: Platform,
        label_key: &LocalizedStringKey,
    ) -> AccessibilityCustomContentKey {
        let _ = label_key;
        platform.never()
    }

    /// `SwiftUICore.AccessibilityCustomContentKey.init(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(_:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn new_localized_string_resource(
        platform: Platform,
        since: Since26_0,
        label: &LocalizedStringResource,
    ) -> AccessibilityCustomContentKey {
        let _ = (since, label);
        platform.never()
    }
}

/// `SwiftUI.AccessibilityDirectTouchOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AccessibilityDirectTouchOptions")
)]
pub struct AccessibilityDirectTouchOptions {
    pub(crate) absent: Absent,
}

impl Clone for AccessibilityDirectTouchOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AccessibilityDirectTouchOptions {
    /// `SwiftUI.AccessibilityDirectTouchOptions.silentOnTouch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "silentOnTouch"))]
    pub fn silent_on_touch(platform: Platform) -> AccessibilityDirectTouchOptions {
        platform.never()
    }

    /// `SwiftUI.AccessibilityDirectTouchOptions.requiresActivation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "requiresActivation"))]
    pub fn requires_activation(platform: Platform) -> AccessibilityDirectTouchOptions {
        platform.never()
    }
}

/// `SwiftUICore.AccessibilityHeadingLevel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "SwiftUICore.AccessibilityHeadingLevel")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AccessibilityHeadingLevel {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "h1"))]
    H1,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "h2"))]
    H2,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "h3"))]
    H3,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "h4"))]
    H4,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "h5"))]
    H5,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "h6"))]
    H6,
}

/// `SwiftUI.AccessibilityLabeledPairRole`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "SwiftUI.AccessibilityLabeledPairRole")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AccessibilityLabeledPairRole {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "label"))]
    Label,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "content"))]
    Content,
}

/// `SwiftUI.AccessibilityRotorContentBuilder`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AccessibilityRotorContentBuilder")
)]
pub struct AccessibilityRotorContentBuilder {
    pub(crate) absent: Absent,
}

impl Clone for AccessibilityRotorContentBuilder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.AccessibilitySystemRotor`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AccessibilitySystemRotor")
)]
pub struct AccessibilitySystemRotor {
    pub(crate) absent: Absent,
}

impl Clone for AccessibilitySystemRotor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AccessibilitySystemRotor {
    /// `SwiftUI.AccessibilitySystemRotor.links(visited:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "links(visited:)"))]
    pub fn links_visited(platform: Platform, visited: bool) -> AccessibilitySystemRotor {
        let _ = visited;
        platform.never()
    }

    /// `SwiftUI.AccessibilitySystemRotor.links`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "links"))]
    pub fn links(platform: Platform) -> AccessibilitySystemRotor {
        platform.never()
    }

    /// `SwiftUI.AccessibilitySystemRotor.headings(level:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "headings(level:)"))]
    pub fn headings_level(
        platform: Platform,
        level: AccessibilityHeadingLevel,
    ) -> AccessibilitySystemRotor {
        let _ = level;
        platform.never()
    }

    /// `SwiftUI.AccessibilitySystemRotor.headings`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "headings"))]
    pub fn headings(platform: Platform) -> AccessibilitySystemRotor {
        platform.never()
    }

    /// `SwiftUI.AccessibilitySystemRotor.boldText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "boldText"))]
    pub fn bold_text(platform: Platform) -> AccessibilitySystemRotor {
        platform.never()
    }

    /// `SwiftUI.AccessibilitySystemRotor.italicText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "italicText"))]
    pub fn italic_text(platform: Platform) -> AccessibilitySystemRotor {
        platform.never()
    }

    /// `SwiftUI.AccessibilitySystemRotor.underlineText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "underlineText"))]
    pub fn underline_text(platform: Platform) -> AccessibilitySystemRotor {
        platform.never()
    }

    /// `SwiftUI.AccessibilitySystemRotor.misspelledWords`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "misspelledWords"))]
    pub fn misspelled_words(platform: Platform) -> AccessibilitySystemRotor {
        platform.never()
    }

    /// `SwiftUI.AccessibilitySystemRotor.images`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "images"))]
    pub fn images(platform: Platform) -> AccessibilitySystemRotor {
        platform.never()
    }

    /// `SwiftUI.AccessibilitySystemRotor.textFields`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "textFields"))]
    pub fn text_fields(platform: Platform) -> AccessibilitySystemRotor {
        platform.never()
    }
}
