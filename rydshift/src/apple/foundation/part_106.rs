// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NetServiceOptions {
    /// `Foundation.NetService.Options.noAutoRename`.
    pub const NO_AUTO_RENAME: NetServiceOptions = NetServiceOptions(1);

    /// `Foundation.NetService.Options.listenForConnections`.
    pub const LISTEN_FOR_CONNECTIONS: NetServiceOptions = NetServiceOptions(2);
}

/// `Foundation.Notification`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.Notification"))]
pub struct Notification {
    pub(crate) absent: Absent,
}

impl Clone for Notification {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Notification {
    /// `Foundation.Notification.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> NsNotificationName {
        match self.absent {}
    }

    /// Sets `Foundation.Notification.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name", set))]
    pub fn set_name(&mut self, value: &NsNotificationName) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Notification.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Notification.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Notification.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.NotificationCenter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NotificationCenter")
)]
pub struct NotificationCenter {
    pub(crate) absent: Absent,
}

impl Clone for NotificationCenter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NotificationCenter {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NotificationCenter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NotificationCenter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NotificationCenter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NotificationCenter {
    /// `Foundation.NotificationCenter.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> NotificationCenter {
        platform.never()
    }

    /// `Foundation.NotificationCenter.post(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "post(_:)"))]
    pub fn post(&self, notification: &Notification) {
        let _ = notification;
        match self.absent {}
    }

    /// `Foundation.NotificationCenter.post(name:object:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "post(name:object:)"))]
    pub fn post_name_object(&self, a_name: &NsNotificationName, an_object: Option<&NsObject>) {
        let _ = (a_name, an_object);
        match self.absent {}
    }

    /// `Foundation.NotificationCenter.removeObserver(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeObserver(_:)"))]
    pub fn remove_observer(&self, observer: &NsObject) {
        let _ = observer;
        match self.absent {}
    }

    /// `Foundation.NotificationCenter.removeObserver(_:name:object:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeObserver(_:name:object:)")
    )]
    pub fn remove_observer_name_object(
        &self,
        observer: &NsObject,
        a_name: Option<&NsNotificationName>,
        an_object: Option<&NsObject>,
    ) {
        let _ = (observer, a_name, an_object);
        match self.absent {}
    }

    /// `Foundation.NotificationCenter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NotificationCenter {
        platform.never()
    }
}

/// `Foundation.NotificationCenter.Notifications`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NotificationCenter.Notifications")
)]
pub struct NotificationCenterNotifications {
    pub(crate) absent: Absent,
}

impl Clone for NotificationCenterNotifications {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NotificationCenterNotifications {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NotificationCenterNotifications) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NotificationCenterNotifications {
    /// `Foundation.NotificationCenter.Notifications.makeAsyncIterator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeAsyncIterator()"))]
    pub fn make_async_iterator(&self) -> NotificationCenterNotificationsIterator {
        match self.absent {}
    }
}

/// `Foundation.NotificationCenter.Notifications.Iterator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NotificationCenter.Notifications.Iterator")
)]
pub struct NotificationCenterNotificationsIterator {
    pub(crate) absent: Absent,
}

impl Clone for NotificationCenterNotificationsIterator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NotificationCenterNotificationsIterator {
    /// `Foundation.NotificationCenter.Notifications.Iterator.next()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "next()", async))]
    pub fn next_(&self) -> Pending<Option<Notification>> {
        match self.absent {}
    }
}

/// `Foundation.NotificationCenter.Publisher`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NotificationCenter.Publisher")
)]
pub struct NotificationCenterPublisher {
    pub(crate) absent: Absent,
}

impl Clone for NotificationCenterPublisher {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
