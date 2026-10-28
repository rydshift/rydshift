// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSplitViewController {
    /// `UIKit.UISplitViewController.preferredSecondaryColumnWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "preferredSecondaryColumnWidth",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn preferred_secondary_column_width(&self, since: SinceIos26_0Catalyst26_0) -> f64 {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UISplitViewController.preferredSecondaryColumnWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "preferredSecondaryColumnWidth",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_preferred_secondary_column_width(
        &self,
        since: SinceIos26_0Catalyst26_0,
        value: f64,
    ) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.minimumSecondaryColumnWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "minimumSecondaryColumnWidth",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn minimum_secondary_column_width(&self, since: SinceIos26_0Catalyst26_0) -> f64 {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UISplitViewController.minimumSecondaryColumnWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "minimumSecondaryColumnWidth",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_minimum_secondary_column_width(&self, since: SinceIos26_0Catalyst26_0, value: f64) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.preferredInspectorColumnWidthFraction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "preferredInspectorColumnWidthFraction",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn preferred_inspector_column_width_fraction(
        &self,
        since: SinceIos26_0Catalyst26_0,
    ) -> f64 {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UISplitViewController.preferredInspectorColumnWidthFraction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "preferredInspectorColumnWidthFraction",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_preferred_inspector_column_width_fraction(
        &self,
        since: SinceIos26_0Catalyst26_0,
        value: f64,
    ) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.preferredInspectorColumnWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "preferredInspectorColumnWidth",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn preferred_inspector_column_width(&self, since: SinceIos26_0Catalyst26_0) -> f64 {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UISplitViewController.preferredInspectorColumnWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "preferredInspectorColumnWidth",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_preferred_inspector_column_width(
        &self,
        since: SinceIos26_0Catalyst26_0,
        value: f64,
    ) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.minimumInspectorColumnWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "minimumInspectorColumnWidth",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn minimum_inspector_column_width(&self, since: SinceIos26_0Catalyst26_0) -> f64 {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UISplitViewController.minimumInspectorColumnWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "minimumInspectorColumnWidth",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_minimum_inspector_column_width(&self, since: SinceIos26_0Catalyst26_0, value: f64) {
        let _ = (since, value);
        match self.absent {}
    }
}

impl UiSplitViewController {
    /// `UIKit.UISplitViewController.maximumInspectorColumnWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "maximumInspectorColumnWidth",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn maximum_inspector_column_width(&self, since: SinceIos26_0Catalyst26_0) -> f64 {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UISplitViewController.maximumInspectorColumnWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "maximumInspectorColumnWidth",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_maximum_inspector_column_width(&self, since: SinceIos26_0Catalyst26_0, value: f64) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.primaryEdge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "primaryEdge"))]
    pub fn primary_edge(&self) -> UiSplitViewControllerPrimaryEdge {
        match self.absent {}
    }

    /// Sets `UIKit.UISplitViewController.primaryEdge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "primaryEdge", set))]
    pub fn set_primary_edge(&self, value: UiSplitViewControllerPrimaryEdge) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.show(_:sender:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "show(_:sender:)"))]
    pub fn show(&self, vc: &UiViewController, sender: Option<&NsObject>) {
        let _ = (vc, sender);
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.showDetailViewController(_:sender:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "showDetailViewController(_:sender:)")
    )]
    pub fn show_detail_view_controller(&self, vc: &UiViewController, sender: Option<&NsObject>) {
        let _ = (vc, sender);
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.primaryBackgroundStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "primaryBackgroundStyle"))]
    pub fn primary_background_style(&self) -> UiSplitViewControllerBackgroundStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UISplitViewController.primaryBackgroundStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "primaryBackgroundStyle", set)
    )]
    pub fn set_primary_background_style(&self, value: UiSplitViewControllerBackgroundStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.automaticDimension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automaticDimension"))]
    pub fn automatic_dimension(main: MainThread) -> f64 {
        main.never()
    }

    /// `UIKit.UISplitViewController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSplitViewController {
        main.never()
    }
}
