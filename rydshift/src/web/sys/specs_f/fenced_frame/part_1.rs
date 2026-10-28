// What `fenced-frame` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Fence {
    /// `Fence.reportEvent`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Fence.reportEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reportEvent", throws))]
    pub fn report_event(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `Fence.reportEvent`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Fence.reportEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reportEvent", throws))]
    pub fn report_event_with_event(&self, event: ReportEventType) -> Result<(), JsError> {
        let _ = event;
        match self.absent {}
    }

    /// `Fence.setReportEventDataForAutomaticBeacons`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Fence.setReportEventDataForAutomaticBeacons`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "setReportEventDataForAutomaticBeacons", throws)
    )]
    pub fn set_report_event_data_for_automatic_beacons(
        &self,
    ) -> Result<(), FenceSetReportEventDataForAutomaticBeaconsError> {
        match self.absent {}
    }

    /// `Fence.setReportEventDataForAutomaticBeacons`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Fence.setReportEventDataForAutomaticBeacons`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "setReportEventDataForAutomaticBeacons", throws)
    )]
    pub fn set_report_event_data_for_automatic_beacons_with_event(
        &self,
        event: &FenceEvent,
    ) -> Result<(), FenceSetReportEventDataForAutomaticBeaconsError> {
        let _ = event;
        match self.absent {}
    }

    /// `Fence.getNestedConfigs`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Fence.getNestedConfigs`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getNestedConfigs", throws))]
    pub fn get_nested_configs(&self) -> Result<Vec<FencedFrameConfig>, FenceGetNestedConfigsError> {
        match self.absent {}
    }
}

impl Window {
    /// `Window.fence`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.fence`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fence"))]
    pub fn fence(&self, feature: crate::web::sys::features::WindowFence) -> Option<Fence> {
        let _ = feature;
        match self.absent {}
    }
}

impl Navigator {
    /// `Navigator.deprecatedReplaceInURN`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.deprecatedReplaceInURN`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "deprecatedReplaceInURN", throws, promise)
    )]
    pub fn deprecated_replace_in_urn(
        &self,
        feature: crate::web::sys::features::NavigatorDeprecatedReplaceInUrn,
        urn_or_config: UrnOrConfig,
        replacements: &[(&str, &str)],
    ) -> Promised<Result<(), TypeError>> {
        let _ = (feature, urn_or_config, replacements);
        match self.absent {}
    }

    /// `Navigator.adAuctionComponents`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.adAuctionComponents`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "adAuctionComponents", throws))]
    pub fn ad_auction_components(
        &self,
        feature: crate::web::sys::features::NavigatorAdAuctionComponents,
        num_ad_components: u16,
    ) -> Result<Vec<String>, InvalidStateError> {
        let _ = (feature, num_ad_components);
        match self.absent {}
    }
}

/// The dictionary `FenceEvent`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct FenceEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "eventType"))]
    pub event_type: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "eventData"))]
    pub event_data: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "destination"))]
    pub destination: Option<Vec<FenceReportingDestination>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "crossOriginExposed"))]
    pub cross_origin_exposed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "once"))]
    pub once: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "destinationURL"))]
    pub destination_url: Option<String>,
}

/// The enumeration `FenceReportingDestination`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FenceReportingDestination {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "buyer"))]
    Buyer,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "seller"))]
    Seller,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "component-seller"))]
    ComponentSeller,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "direct-seller"))]
    DirectSeller,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "shared-storage-select-url"))]
    SharedStorageSelectUrl,
}
