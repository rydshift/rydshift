// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSplitViewController {
    /// Sets `UIKit.UISplitViewController.preferredSupplementaryColumnWidthFraction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredSupplementaryColumnWidthFraction", set)
    )]
    pub fn set_preferred_supplementary_column_width_fraction(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.preferredSupplementaryColumnWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredSupplementaryColumnWidth")
    )]
    pub fn preferred_supplementary_column_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UISplitViewController.preferredSupplementaryColumnWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredSupplementaryColumnWidth", set)
    )]
    pub fn set_preferred_supplementary_column_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.minimumSupplementaryColumnWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumSupplementaryColumnWidth")
    )]
    pub fn minimum_supplementary_column_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UISplitViewController.minimumSupplementaryColumnWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumSupplementaryColumnWidth", set)
    )]
    pub fn set_minimum_supplementary_column_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.maximumSupplementaryColumnWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumSupplementaryColumnWidth")
    )]
    pub fn maximum_supplementary_column_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UISplitViewController.maximumSupplementaryColumnWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumSupplementaryColumnWidth", set)
    )]
    pub fn set_maximum_supplementary_column_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.supplementaryColumnWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supplementaryColumnWidth"))]
    pub fn supplementary_column_width(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UISplitViewController.preferredSecondaryColumnWidthFraction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "preferredSecondaryColumnWidthFraction",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn preferred_secondary_column_width_fraction(
        &self,
        since: SinceIos26_0Catalyst26_0,
    ) -> f64 {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UISplitViewController.preferredSecondaryColumnWidthFraction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "preferredSecondaryColumnWidthFraction",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_preferred_secondary_column_width_fraction(
        &self,
        since: SinceIos26_0Catalyst26_0,
        value: f64,
    ) {
        let _ = (since, value);
        match self.absent {}
    }
}
