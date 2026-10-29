// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsExpression {
    /// `Foundation.NSExpression.predicate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "predicate"))]
    pub fn predicate(&self) -> NsPredicate {
        match self.absent {}
    }

    /// `Foundation.NSExpression.left`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "left"))]
    pub fn left(&self) -> NsExpression {
        match self.absent {}
    }

    /// `Foundation.NSExpression.right`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "right"))]
    pub fn right(&self) -> NsExpression {
        match self.absent {}
    }

    /// `Foundation.NSExpression.true`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "true"))]
    pub fn true_(&self) -> NsExpression {
        match self.absent {}
    }

    /// `Foundation.NSExpression.false`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "false"))]
    pub fn false_(&self) -> NsExpression {
        match self.absent {}
    }

    /// `Foundation.NSExpression.allowEvaluation()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "allowEvaluation()"))]
    pub fn allow_evaluation(&self) {
        match self.absent {}
    }

    /// `Foundation.NSExpression.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsExpression {
        platform.never()
    }

    /// `Foundation.NSExpression.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSExpression.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSExtensionContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSExtensionContext")
)]
pub struct NsExtensionContext {
    pub(crate) absent: Absent,
}

impl Clone for NsExtensionContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsExtensionContext {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSExtensionContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsExtensionContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsExtensionContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsExtensionContext {
    /// `Foundation.NSExtensionContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsExtensionContext {
        platform.never()
    }
}

/// `Foundation.NSFileCoordinator`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSFileCoordinator"))]
pub struct NsFileCoordinator {
    pub(crate) absent: Absent,
}

impl Clone for NsFileCoordinator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFileCoordinator {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSFileCoordinator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsFileCoordinator> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsFileCoordinator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsFileCoordinator {
    /// `Foundation.NSFileCoordinator.addFilePresenter(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "addFilePresenter(_:)"))]
    pub fn add_file_presenter(platform: Platform, file_presenter: &AnyNsFilePresenter) {
        let _ = file_presenter;
        platform.never()
    }

    /// `Foundation.NSFileCoordinator.removeFilePresenter(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "removeFilePresenter(_:)")
    )]
    pub fn remove_file_presenter(platform: Platform, file_presenter: &AnyNsFilePresenter) {
        let _ = file_presenter;
        platform.never()
    }

    /// `Foundation.NSFileCoordinator.filePresenters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "filePresenters"))]
    pub fn file_presenters(platform: Platform) -> Vec<AnyNsFilePresenter> {
        platform.never()
    }

    /// `Foundation.NSFileCoordinator.init(filePresenter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(filePresenter:)"))]
    pub fn with_file_presenter(
        platform: Platform,
        file_presenter_or_nil: Option<&AnyNsFilePresenter>,
    ) -> NsFileCoordinator {
        let _ = file_presenter_or_nil;
        platform.never()
    }

    /// `Foundation.NSFileCoordinator.purposeIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "purposeIdentifier"))]
    pub fn purpose_identifier(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.NSFileCoordinator.purposeIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "purposeIdentifier", set))]
    pub fn set_purpose_identifier(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSFileCoordinator.item(at:willMoveTo:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "item(at:willMoveTo:)"))]
    pub fn item_at_will_move_to(&self, old_url: &Url, new_url: &Url) {
        let _ = (old_url, new_url);
        match self.absent {}
    }

    /// `Foundation.NSFileCoordinator.item(at:didMoveTo:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "item(at:didMoveTo:)"))]
    pub fn item_at_did_move_to(&self, old_url: &Url, new_url: &Url) {
        let _ = (old_url, new_url);
        match self.absent {}
    }

    /// `Foundation.NSFileCoordinator.cancel()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cancel()"))]
    pub fn cancel(&self) {
        match self.absent {}
    }

    /// `Foundation.NSFileCoordinator.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsFileCoordinator {
        platform.never()
    }
}
