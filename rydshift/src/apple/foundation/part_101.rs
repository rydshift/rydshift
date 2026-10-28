// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
    absent: Absent,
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
    absent: Absent,
}

impl Clone for NotificationCenterNotificationsIterator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `Foundation.NotificationCenter.Publisher`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NotificationCenter.Publisher")
)]
pub struct NotificationCenterPublisher {
    absent: Absent,
}

impl Clone for NotificationCenterPublisher {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NotificationCenterPublisher {
    /// `Foundation.NotificationCenter.Publisher.center`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "center"))]
    pub fn center(&self) -> NotificationCenter {
        match self.absent {}
    }
}

/// `Foundation.NotificationQueue`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NotificationQueue"))]
pub struct NotificationQueue {
    absent: Absent,
}

impl Clone for NotificationQueue {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NotificationQueue {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NotificationQueue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NotificationQueue> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NotificationQueue) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NotificationQueue {
    /// `Foundation.NotificationQueue.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> NotificationQueue {
        platform.never()
    }

    /// `Foundation.NotificationQueue.init(notificationCenter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(notificationCenter:)"))]
    pub fn with_notification_center(
        platform: Platform,
        notification_center: &NotificationCenter,
    ) -> NotificationQueue {
        let _ = notification_center;
        platform.never()
    }

    /// `Foundation.NotificationQueue.enqueue(_:postingStyle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "enqueue(_:postingStyle:)"))]
    pub fn enqueue(
        &self,
        notification: &Notification,
        posting_style: NotificationQueuePostingStyle,
    ) {
        let _ = (notification, posting_style);
        match self.absent {}
    }

    /// `Foundation.NotificationQueue.dequeueNotifications(matching:coalesceMask:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dequeueNotifications(matching:coalesceMask:)")
    )]
    pub fn dequeue_notifications(&self, notification: &Notification, coalesce_mask: isize) {
        let _ = (notification, coalesce_mask);
        match self.absent {}
    }

    /// `Foundation.NotificationQueue.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NotificationQueue {
        platform.never()
    }
}

/// `Foundation.NotificationQueue.NotificationCoalescing`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NotificationQueue.NotificationCoalescing", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationQueueNotificationCoalescing(pub usize);

impl NotificationQueueNotificationCoalescing {
    /// `Foundation.NotificationQueue.NotificationCoalescing.none`.
    pub const NONE: NotificationQueueNotificationCoalescing =
        NotificationQueueNotificationCoalescing(0);

    /// `Foundation.NotificationQueue.NotificationCoalescing.onName`.
    pub const ON_NAME: NotificationQueueNotificationCoalescing =
        NotificationQueueNotificationCoalescing(1);

    /// `Foundation.NotificationQueue.NotificationCoalescing.onSender`.
    pub const ON_SENDER: NotificationQueueNotificationCoalescing =
        NotificationQueueNotificationCoalescing(2);
}

impl std::ops::BitOr for NotificationQueueNotificationCoalescing {
    type Output = NotificationQueueNotificationCoalescing;

    fn bitor(
        self,
        other: NotificationQueueNotificationCoalescing,
    ) -> NotificationQueueNotificationCoalescing {
        NotificationQueueNotificationCoalescing(self.0 | other.0)
    }
}
