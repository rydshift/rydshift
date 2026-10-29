// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl RectangleCornerRadii {
    /// `SwiftUI.RectangleCornerRadii.topLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topLeading"))]
    pub fn top_leading(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.RectangleCornerRadii.topLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topLeading", set))]
    pub fn set_top_leading(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.RectangleCornerRadii.bottomLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomLeading"))]
    pub fn bottom_leading(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.RectangleCornerRadii.bottomLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomLeading", set))]
    pub fn set_bottom_leading(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.RectangleCornerRadii.bottomTrailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomTrailing"))]
    pub fn bottom_trailing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.RectangleCornerRadii.bottomTrailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomTrailing", set))]
    pub fn set_bottom_trailing(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.RectangleCornerRadii.topTrailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topTrailing"))]
    pub fn top_trailing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.RectangleCornerRadii.topTrailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topTrailing", set))]
    pub fn set_top_trailing(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.RectangleCornerRadii.init(topLeading:bottomLeading:bottomTrailing:topTrailing:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(topLeading:bottomLeading:bottomTrailing:topTrailing:)")
    )]
    pub fn with_top_leading_bottom_leading_bottom_trailing_top_trailing(
        platform: Platform,
        top_leading: f64,
        bottom_leading: f64,
        bottom_trailing: f64,
        top_trailing: f64,
    ) -> RectangleCornerRadii {
        let _ = (top_leading, bottom_leading, bottom_trailing, top_trailing);
        platform.never()
    }
}

/// `SwiftUI.RedactionReasons`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.RedactionReasons"))]
pub struct RedactionReasons {
    pub(crate) absent: Absent,
}

impl Clone for RedactionReasons {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl RedactionReasons {
    /// `SwiftUI.RedactionReasons.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.RedactionReasons.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> RedactionReasons {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.RedactionReasons.placeholder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "placeholder"))]
    pub fn placeholder(platform: Platform) -> RedactionReasons {
        platform.never()
    }

    /// `SwiftUI.RedactionReasons.privacy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "privacy"))]
    pub fn privacy(platform: Platform) -> RedactionReasons {
        platform.never()
    }

    /// `SwiftUI.RedactionReasons.invalidated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "invalidated"))]
    pub fn invalidated(platform: Platform) -> RedactionReasons {
        platform.never()
    }
}

/// `SwiftUI.RefreshAction`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.RefreshAction"))]
pub struct RefreshAction {
    pub(crate) absent: Absent,
}

impl Clone for RefreshAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl RefreshAction {
    /// `SwiftUI.RefreshAction.callAsFunction()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "callAsFunction()", async))]
    pub fn call_as_function(&self) -> Pending<()> {
        match self.absent {}
    }
}

/// `SwiftUI.RenameAction`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.RenameAction"))]
pub struct RenameAction {
    pub(crate) absent: Absent,
}

impl Clone for RenameAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl RenameAction {
    /// `SwiftUI.RenameAction.callAsFunction()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "callAsFunction()"))]
    pub fn call_as_function(&self) {
        match self.absent {}
    }
}

/// `SwiftUI.RenameButton`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.RenameButton"))]
pub struct RenameButton<Label: View> {
    pub(crate) absent: Absent,
    label: PhantomData<Label>,
}

impl<Label: View> Clone for RenameButton<Label> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.label;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.RenameButton` to `SwiftUI.View`.
impl<Label: View> View for RenameButton<Label> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.label);
        main.never::<SomeView>()
    }
}

/// `SwiftUI.ResetFocusAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ResetFocusAction", available = "macOS 15.0")
)]
pub struct ResetFocusAction {
    pub(crate) absent: Absent,
}

impl Clone for ResetFocusAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ResetFocusAction {
    /// `SwiftUI.ResetFocusAction.callAsFunction(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "callAsFunction(in:)", available = "macOS 15.0")
    )]
    pub fn call_as_function(&self, namespace: &NamespaceId) {
        let _ = namespace;
        match self.absent {}
    }
}
