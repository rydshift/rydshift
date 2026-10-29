// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl<Content: View, Background: View> UiHostingConfiguration<Content, Background> {
    /// `SwiftUI.UIHostingConfiguration.margins(_:_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "margins(_:_:)", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn margins_f64(
        &self,
        edges: &EdgeSet,
        length: f64,
    ) -> UiHostingConfiguration<Content, Background> {
        let _ = (edges, length);
        match self.absent {}
    }

    /// `SwiftUI.UIHostingConfiguration.margins(_:_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "margins(_:_:)", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn margins_edge_insets(
        &self,
        edges: &EdgeSet,
        insets: &EdgeInsets,
    ) -> UiHostingConfiguration<Content, Background> {
        let _ = (edges, insets);
        match self.absent {}
    }

    /// `SwiftUI.UIHostingConfiguration.minSize(width:height:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "minSize(width:height:)",
            available = "iOS 18.0, macCatalyst 18.0",
            measured = "width",
            measured = "height"
        )
    )]
    pub fn min_size(
        &self,
        width: Option<f64>,
        height: Option<f64>,
    ) -> UiHostingConfiguration<Content, Background> {
        let _ = (width, height);
        match self.absent {}
    }
}

/// `SwiftUI.UIHostingControllerSizingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.UIHostingControllerSizingOptions",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct UiHostingControllerSizingOptions {
    pub(crate) absent: Absent,
}

impl Clone for UiHostingControllerSizingOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiHostingControllerSizingOptions {
    /// `SwiftUI.UIHostingControllerSizingOptions.rawValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "rawValue", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn raw_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.UIHostingControllerSizingOptions.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: isize,
    ) -> UiHostingControllerSizingOptions {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.UIHostingControllerSizingOptions.preferredContentSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "preferredContentSize",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn preferred_content_size(platform: Platform) -> UiHostingControllerSizingOptions {
        platform.never()
    }

    /// `SwiftUI.UIHostingControllerSizingOptions.intrinsicContentSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "intrinsicContentSize",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn intrinsic_content_size(platform: Platform) -> UiHostingControllerSizingOptions {
        platform.never()
    }
}

/// `SwiftUI.UnevenRoundedRectangle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.UnevenRoundedRectangle")
)]
pub struct UnevenRoundedRectangle {
    pub(crate) absent: Absent,
}

impl Clone for UnevenRoundedRectangle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.UnevenRoundedRectangle` to `SwiftUI.View`.
impl View for UnevenRoundedRectangle {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

impl UnevenRoundedRectangle {
    /// `SwiftUI.UnevenRoundedRectangle.cornerRadii`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cornerRadii"))]
    pub fn corner_radii(&self) -> RectangleCornerRadii {
        match self.absent {}
    }

    /// Sets `SwiftUI.UnevenRoundedRectangle.cornerRadii`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cornerRadii", set))]
    pub fn set_corner_radii(&mut self, value: &RectangleCornerRadii) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.UnevenRoundedRectangle.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> RoundedCornerStyle {
        match self.absent {}
    }

    /// Sets `SwiftUI.UnevenRoundedRectangle.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style", set))]
    pub fn set_style(&mut self, value: RoundedCornerStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.UnevenRoundedRectangle.init(cornerRadii:style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cornerRadii:style:)"))]
    pub fn with_corner_radii_style(
        platform: Platform,
        corner_radii: &RectangleCornerRadii,
        style: RoundedCornerStyle,
    ) -> UnevenRoundedRectangle {
        let _ = (corner_radii, style);
        platform.never()
    }

    /// `SwiftUI.UnevenRoundedRectangle.init(topLeadingRadius:bottomLeadingRadius:bottomTrailingRadius:topTrailingRadius:style:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(topLeadingRadius:bottomLeadingRadius:bottomTrailingRadius:topTrailingRadius:style:)"
        )
    )]
    pub fn with_top_leading_radius_bottom_leading_radius_bottom_trailing_radius_top_trailing_radius_style(
        platform: Platform,
        top_leading_radius: f64,
        bottom_leading_radius: f64,
        bottom_trailing_radius: f64,
        top_trailing_radius: f64,
        style: RoundedCornerStyle,
    ) -> UnevenRoundedRectangle {
        let _ = (
            top_leading_radius,
            bottom_leading_radius,
            bottom_trailing_radius,
            top_trailing_radius,
            style,
        );
        platform.never()
    }

    /// `SwiftUI.UnevenRoundedRectangle.path(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "path(in:)"))]
    pub fn path(&self, rect: CgRect) -> Path {
        let _ = rect;
        match self.absent {}
    }
}

/// `SwiftUI.UnifiedCompactWindowToolbarStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.UnifiedCompactWindowToolbarStyle",
        available = "macOS 15.0"
    )
)]
pub struct UnifiedCompactWindowToolbarStyle {
    pub(crate) absent: Absent,
}

impl Clone for UnifiedCompactWindowToolbarStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
