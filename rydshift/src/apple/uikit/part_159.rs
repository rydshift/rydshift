// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCubicTimingParameters {
    /// `UIKit.UICubicTimingParameters.animationCurve`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animationCurve"))]
    pub fn animation_curve(&self) -> UiViewAnimationCurve {
        match self.absent {}
    }

    /// `UIKit.UICubicTimingParameters.controlPoint1`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "controlPoint1"))]
    pub fn control_point1(&self) -> CgPoint {
        match self.absent {}
    }

    /// `UIKit.UICubicTimingParameters.controlPoint2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "controlPoint2"))]
    pub fn control_point2(&self) -> CgPoint {
        match self.absent {}
    }

    /// `UIKit.UICubicTimingParameters.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCubicTimingParameters {
        main.never()
    }

    /// `UIKit.UICubicTimingParameters.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiCubicTimingParameters> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UICubicTimingParameters.init(animationCurve:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(animationCurve:)"))]
    pub fn with_animation_curve(
        main: MainThread,
        curve: UiViewAnimationCurve,
    ) -> UiCubicTimingParameters {
        let _ = curve;
        main.never()
    }

    /// `UIKit.UICubicTimingParameters.init(controlPoint1:controlPoint2:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(controlPoint1:controlPoint2:)")
    )]
    pub fn with_control_point1_control_point2(
        main: MainThread,
        point_1: CgPoint,
        point_2: CgPoint,
    ) -> UiCubicTimingParameters {
        let _ = (point_1, point_2);
        main.never()
    }

    /// `UIKit.UICubicTimingParameters.timingCurveType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timingCurveType"))]
    pub fn timing_curve_type(&self) -> UiTimingCurveType {
        match self.absent {}
    }

    /// `UIKit.UICubicTimingParameters.cubicTimingParameters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cubicTimingParameters"))]
    pub fn cubic_timing_parameters(&self) -> Option<UiCubicTimingParameters> {
        match self.absent {}
    }

    /// `UIKit.UICubicTimingParameters.springTimingParameters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "springTimingParameters"))]
    pub fn spring_timing_parameters(&self) -> Option<UiSpringTimingParameters> {
        match self.absent {}
    }
}

impl UiCubicTimingParameters {
    /// `UIKit.UICubicTimingParameters.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `UIKit.UIDataDetectorTypes`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIDataDetectorTypes", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiDataDetectorTypes(pub usize);

impl std::ops::BitOr for UiDataDetectorTypes {
    type Output = UiDataDetectorTypes;

    fn bitor(self, other: UiDataDetectorTypes) -> UiDataDetectorTypes {
        UiDataDetectorTypes(self.0 | other.0)
    }
}

impl UiDataDetectorTypes {
    /// `UIKit.UIDataDetectorTypes.phoneNumber`.
    pub const PHONE_NUMBER: UiDataDetectorTypes = UiDataDetectorTypes(1);

    /// `UIKit.UIDataDetectorTypes.link`.
    pub const LINK: UiDataDetectorTypes = UiDataDetectorTypes(2);

    /// `UIKit.UIDataDetectorTypes.address`.
    pub const ADDRESS: UiDataDetectorTypes = UiDataDetectorTypes(4);

    /// `UIKit.UIDataDetectorTypes.calendarEvent`.
    pub const CALENDAR_EVENT: UiDataDetectorTypes = UiDataDetectorTypes(8);

    /// `UIKit.UIDataDetectorTypes.shipmentTrackingNumber`.
    pub const SHIPMENT_TRACKING_NUMBER: UiDataDetectorTypes = UiDataDetectorTypes(16);

    /// `UIKit.UIDataDetectorTypes.flightNumber`.
    pub const FLIGHT_NUMBER: UiDataDetectorTypes = UiDataDetectorTypes(32);

    /// `UIKit.UIDataDetectorTypes.lookupSuggestion`.
    pub const LOOKUP_SUGGESTION: UiDataDetectorTypes = UiDataDetectorTypes(64);

    /// `UIKit.UIDataDetectorTypes.money`.
    pub const MONEY: UiDataDetectorTypes = UiDataDetectorTypes(128);

    /// `UIKit.UIDataDetectorTypes.physicalValue`.
    pub const PHYSICAL_VALUE: UiDataDetectorTypes = UiDataDetectorTypes(256);

    /// `UIKit.UIDataDetectorTypes.all`.
    pub const ALL: UiDataDetectorTypes = UiDataDetectorTypes(18446744073709551615);
}

/// `any UIKit.UIDataSourceModelAssociation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIDataSourceModelAssociation", main_actor)
)]
pub struct AnyUiDataSourceModelAssociation {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiDataSourceModelAssociation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiDataSourceModelAssociation {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiDataSourceModelAssociation) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiDataSourceModelAssociation {
    /// An object that conforms to `UIKit.UIDataSourceModelAssociation` by `value`'s impl of `UiDataSourceModelAssociation`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiDataSourceModelAssociation>(
        main: MainThread,
        value: T,
    ) -> AnyUiDataSourceModelAssociation {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIDataSourceModelAssociation`, which a type conforms to through an adapter: `AnyUiDataSourceModelAssociation::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIDataSourceModelAssociation")
)]
pub trait UiDataSourceModelAssociation: Sized + 'static {
    /// `UIKit.UIDataSourceModelAssociation.indexPathForElement(withModelIdentifier:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "indexPathForElement(withModelIdentifier:in:)")
    )]
    fn index_path_for_element(
        &self,
        main: MainThread,
        identifier: String,
        view: UiView,
    ) -> Option<IndexPath>;

    /// `UIKit.UIDataSourceModelAssociation.modelIdentifierForElement(at:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "modelIdentifierForElement(at:in:)")
    )]
    fn model_identifier_for_element(
        &self,
        main: MainThread,
        idx: IndexPath,
        view: UiView,
    ) -> Option<String>;
}
