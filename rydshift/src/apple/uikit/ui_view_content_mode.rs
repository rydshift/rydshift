// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIView.ContentMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIView.ContentMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiViewContentMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "scaleToFill"))]
    ScaleToFill,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "scaleAspectFit"))]
    ScaleAspectFit,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "scaleAspectFill"))]
    ScaleAspectFill,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "redraw"))]
    Redraw,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "center"))]
    Center,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "top"))]
    Top,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottom"))]
    Bottom,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "right"))]
    Right,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "topLeft"))]
    TopLeft,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "topRight"))]
    TopRight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottomLeft"))]
    BottomLeft,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottomRight"))]
    BottomRight,
}

/// `UIKit.UIViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIViewController", main_actor)
)]
pub struct UiViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiViewController {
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

    /// The value, where `object` is a `UIKit.UIViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiViewController {
    /// `UIKit.UIViewController.traitOverrides`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitOverrides"))]
    pub fn trait_overrides(&self) -> UiTraitOverrides {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.traitOverrides`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitOverrides", set))]
    pub fn set_trait_overrides(&self, value: &UiTraitOverrides) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.setContentScrollView(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setContentScrollView(_:)"))]
    pub fn set_content_scroll_view(&self, scroll_view: Option<&UiScrollView>) {
        let _ = scroll_view;
        match self.absent {}
    }

    /// `UIKit.UIViewController.contentUnavailableConfigurationState`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentUnavailableConfigurationState")
    )]
    pub fn content_unavailable_configuration_state(
        &self,
    ) -> UiContentUnavailableConfigurationState {
        match self.absent {}
    }

    /// `UIKit.UIViewController.updateContentUnavailableConfiguration(using:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "updateContentUnavailableConfiguration(using:)")
    )]
    pub fn update_content_unavailable_configuration(
        &self,
        state: &UiContentUnavailableConfigurationState,
    ) {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UIViewController.tab`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tab"))]
    pub fn tab(&self) -> Option<UiTab> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiViewController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UIViewController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiViewController> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIViewController.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view", set))]
    pub fn set_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }
}
