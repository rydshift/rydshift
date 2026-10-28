// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiStackView {
    /// `UIKit.UIStackView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiStackView {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIStackView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> UiStackView {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIStackView.init(arrangedSubviews:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(arrangedSubviews:)"))]
    pub fn with_arranged_subviews(main: MainThread, views: &[&UiView]) -> UiStackView {
        let _ = views;
        main.never()
    }

    /// `UIKit.UIStackView.arrangedSubviews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arrangedSubviews"))]
    pub fn arranged_subviews(&self) -> Vec<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIStackView.addArrangedSubview(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addArrangedSubview(_:)"))]
    pub fn add_arranged_subview(&self, view: &UiView) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIStackView.removeArrangedSubview(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeArrangedSubview(_:)"))]
    pub fn remove_arranged_subview(&self, view: &UiView) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIStackView.insertArrangedSubview(_:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertArrangedSubview(_:at:)")
    )]
    pub fn insert_arranged_subview(&self, view: &UiView, stack_index: isize) {
        let _ = (view, stack_index);
        match self.absent {}
    }

    /// `UIKit.UIStackView.axis`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "axis"))]
    pub fn axis(&self) -> NsLayoutConstraintAxis {
        match self.absent {}
    }

    /// Sets `UIKit.UIStackView.axis`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "axis", set))]
    pub fn set_axis(&self, value: NsLayoutConstraintAxis) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIStackView.distribution`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "distribution"))]
    pub fn distribution(&self) -> UiStackViewDistribution {
        match self.absent {}
    }
}

impl UiStackView {
    /// Sets `UIKit.UIStackView.distribution`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "distribution", set))]
    pub fn set_distribution(&self, value: UiStackViewDistribution) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIStackView.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> UiStackViewAlignment {
        match self.absent {}
    }

    /// Sets `UIKit.UIStackView.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment", set))]
    pub fn set_alignment(&self, value: UiStackViewAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIStackView.spacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "spacing"))]
    pub fn spacing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIStackView.spacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "spacing", set))]
    pub fn set_spacing(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIStackView.setCustomSpacing(_:after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setCustomSpacing(_:after:)"))]
    pub fn set_custom_spacing(&self, spacing: f64, arranged_subview: &UiView) {
        let _ = (spacing, arranged_subview);
        match self.absent {}
    }

    /// `UIKit.UIStackView.customSpacing(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "customSpacing(after:)"))]
    pub fn custom_spacing(&self, arranged_subview: &UiView) -> f64 {
        let _ = arranged_subview;
        match self.absent {}
    }

    /// `UIKit.UIStackView.isBaselineRelativeArrangement`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isBaselineRelativeArrangement")
    )]
    pub fn is_baseline_relative_arrangement(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIStackView.isBaselineRelativeArrangement`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isBaselineRelativeArrangement", set)
    )]
    pub fn set_is_baseline_relative_arrangement(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIStackView.isLayoutMarginsRelativeArrangement`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isLayoutMarginsRelativeArrangement")
    )]
    pub fn is_layout_margins_relative_arrangement(&self) -> bool {
        match self.absent {}
    }
}

impl UiStackView {
    /// Sets `UIKit.UIStackView.isLayoutMarginsRelativeArrangement`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isLayoutMarginsRelativeArrangement", set)
    )]
    pub fn set_is_layout_margins_relative_arrangement(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIStackView.spacingUseDefault`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "spacingUseDefault"))]
    pub fn spacing_use_default(main: MainThread) -> f64 {
        main.never()
    }

    /// `UIKit.UIStackView.spacingUseSystem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "spacingUseSystem"))]
    pub fn spacing_use_system(main: MainThread) -> f64 {
        main.never()
    }

    /// `UIKit.UIStackView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiStackView {
        main.never()
    }
}

/// `UIKit.UIStackView.Alignment`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIStackView.Alignment"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiStackViewAlignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fill"))]
    Fill,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leading"))]
    Leading,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "firstBaseline"))]
    FirstBaseline,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "center"))]
    Center,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "trailing"))]
    Trailing,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "lastBaseline"))]
    LastBaseline,
}

/// `UIKit.UIStackView.Distribution`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIStackView.Distribution")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiStackViewDistribution {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fill"))]
    Fill,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fillEqually"))]
    FillEqually,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fillProportionally"))]
    FillProportionally,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "equalSpacing"))]
    EqualSpacing,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "equalCentering"))]
    EqualCentering,
}
