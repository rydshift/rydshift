// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AccessibilityCustomContentKey {
    /// `SwiftUI.AccessibilityCustomContentKey.init(_:id:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:id:)"))]
    pub fn with_id_text(
        platform: Platform,
        label: &Text,
        id: &str,
    ) -> AccessibilityCustomContentKey {
        let _ = (label, id);
        platform.never()
    }

    /// `SwiftUI.AccessibilityCustomContentKey.init(_:id:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:id:)"))]
    pub fn with_id_localized_string_key(
        platform: Platform,
        label_key: &LocalizedStringKey,
        id: &str,
    ) -> AccessibilityCustomContentKey {
        let _ = (label_key, id);
        platform.never()
    }

    /// `SwiftUI.AccessibilityCustomContentKey.init(_:id:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:id:)"))]
    pub fn with_id_localized_string_resource(
        platform: Platform,
        label: &LocalizedStringResource,
        id: &str,
    ) -> AccessibilityCustomContentKey {
        let _ = (label, id);
        platform.never()
    }

    /// `SwiftUI.AccessibilityCustomContentKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_localized_string_key(
        platform: Platform,
        label_key: &LocalizedStringKey,
    ) -> AccessibilityCustomContentKey {
        let _ = label_key;
        platform.never()
    }

    /// `SwiftUI.AccessibilityCustomContentKey.init(_:)`.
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

/// `SwiftUI.AccessibilityHeadingLevel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "SwiftUI.AccessibilityHeadingLevel")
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

/// `SwiftUI.AccessibilityRotorContent`, which a type conforms to itself.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "SwiftUI.AccessibilityRotorContent")
)]
pub trait AccessibilityRotorContent: Sized {
    /// `SwiftUI.AccessibilityRotorContent.body`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "body", property))]
    fn body(&self, main: MainThread) -> impl AccessibilityRotorContent;
}

/// `some SwiftUI.AccessibilityRotorContent`: a value only Swift knows the type of.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(opaque = "SwiftUI.AccessibilityRotorContent")
)]
pub struct SomeAccessibilityRotorContent {
    absent: Absent,
}

/// The platform's own conformance of `some SwiftUI.AccessibilityRotorContent` to `SwiftUI.AccessibilityRotorContent`.
impl AccessibilityRotorContent for SomeAccessibilityRotorContent {
    fn body(&self, main: MainThread) -> impl AccessibilityRotorContent {
        let _ = self.absent;
        main.never::<SomeAccessibilityRotorContent>()
    }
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
