// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMeasurement {
    /// `Foundation.NSMeasurement.unit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unit"))]
    pub fn unit(&self) -> Unit {
        match self.absent {}
    }

    /// `Foundation.NSMeasurement.doubleValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "doubleValue"))]
    pub fn double_value(&self) -> f64 {
        match self.absent {}
    }

    /// `Foundation.NSMeasurement.init(doubleValue:unit:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(doubleValue:unit:)"))]
    pub fn with_double_value_unit(
        platform: Platform,
        double_value: f64,
        unit: &Unit,
    ) -> NsMeasurement {
        let _ = (double_value, unit);
        platform.never()
    }

    /// `Foundation.NSMeasurement.canBeConverted(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "canBeConverted(to:)"))]
    pub fn can_be_converted(&self, unit: &Unit) -> bool {
        let _ = unit;
        match self.absent {}
    }

    /// `Foundation.NSMeasurement.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsMeasurement> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSMeasurement.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSMeasurement.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSMetadataItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSMetadataItem"))]
pub struct NsMetadataItem {
    pub(crate) absent: Absent,
}

impl Clone for NsMetadataItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMetadataItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSMetadataItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMetadataItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMetadataItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsMetadataItem {
    /// `Foundation.NSMetadataItem.init(url:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(url:)", available = "macOS 15.0")
    )]
    pub fn with_url(platform: Platform, url: &Url) -> Option<NsMetadataItem> {
        let _ = url;
        platform.never()
    }

    /// `Foundation.NSMetadataItem.attributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributes"))]
    pub fn attributes(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSMetadataItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMetadataItem {
        platform.never()
    }
}

/// `Foundation.NSMetadataQuery`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSMetadataQuery"))]
pub struct NsMetadataQuery {
    pub(crate) absent: Absent,
}

impl Clone for NsMetadataQuery {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMetadataQuery {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSMetadataQuery`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMetadataQuery> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMetadataQuery) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsMetadataQuery {
    /// `Foundation.NSMetadataQuery.predicate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "predicate"))]
    pub fn predicate(&self) -> Option<NsPredicate> {
        match self.absent {}
    }

    /// Sets `Foundation.NSMetadataQuery.predicate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "predicate", set))]
    pub fn set_predicate(&self, value: Option<&NsPredicate>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMetadataQuery.sortDescriptors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sortDescriptors"))]
    pub fn sort_descriptors(&self) -> Vec<NsSortDescriptor> {
        match self.absent {}
    }

    /// Sets `Foundation.NSMetadataQuery.sortDescriptors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sortDescriptors", set))]
    pub fn set_sort_descriptors(&self, value: &[&NsSortDescriptor]) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMetadataQuery.valueListAttributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "valueListAttributes"))]
    pub fn value_list_attributes(&self) -> Vec<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSMetadataQuery.valueListAttributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "valueListAttributes", set))]
    pub fn set_value_list_attributes(&self, value: &[&str]) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMetadataQuery.groupingAttributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "groupingAttributes"))]
    pub fn grouping_attributes(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `Foundation.NSMetadataQuery.groupingAttributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "groupingAttributes", set))]
    pub fn set_grouping_attributes(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSMetadataQuery.notificationBatchingInterval`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "notificationBatchingInterval")
    )]
    pub fn notification_batching_interval(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `Foundation.NSMetadataQuery.notificationBatchingInterval`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "notificationBatchingInterval", set)
    )]
    pub fn set_notification_batching_interval(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}
