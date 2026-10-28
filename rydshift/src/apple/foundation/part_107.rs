// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NotificationCenterPublisher {
    /// `Foundation.NotificationCenter.Publisher.center`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "center"))]
    pub fn center(&self) -> NotificationCenter {
        match self.absent {}
    }

    /// `Foundation.NotificationCenter.Publisher.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> NsNotificationName {
        match self.absent {}
    }
}

/// `Foundation.NotificationQueue`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NotificationQueue"))]
pub struct NotificationQueue {
    pub(crate) absent: Absent,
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
    pub fn enqueue_posting_style(
        &self,
        notification: &Notification,
        posting_style: NotificationQueuePostingStyle,
    ) {
        let _ = (notification, posting_style);
        match self.absent {}
    }

    /// `Foundation.NotificationQueue.enqueue(_:postingStyle:coalesceMask:forModes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "enqueue(_:postingStyle:coalesceMask:forModes:)")
    )]
    pub fn enqueue_posting_style_coalesce_mask_for_modes(
        &self,
        notification: &Notification,
        posting_style: NotificationQueuePostingStyle,
        coalesce_mask: NotificationQueueNotificationCoalescing,
        modes: Option<&[&RunLoopMode]>,
    ) {
        let _ = (notification, posting_style, coalesce_mask, modes);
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

impl std::ops::BitOr for NotificationQueueNotificationCoalescing {
    type Output = NotificationQueueNotificationCoalescing;

    fn bitor(
        self,
        other: NotificationQueueNotificationCoalescing,
    ) -> NotificationQueueNotificationCoalescing {
        NotificationQueueNotificationCoalescing(self.0 | other.0)
    }
}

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

/// `Foundation.NotificationQueue.PostingStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NotificationQueue.PostingStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NotificationQueuePostingStyle(pub usize);

impl NotificationQueuePostingStyle {
    /// `Foundation.NotificationQueue.PostingStyle.whenIdle`.
    pub const WHEN_IDLE: NotificationQueuePostingStyle = NotificationQueuePostingStyle(1);

    /// `Foundation.NotificationQueue.PostingStyle.asap`.
    pub const ASAP: NotificationQueuePostingStyle = NotificationQueuePostingStyle(2);

    /// `Foundation.NotificationQueue.PostingStyle.now`.
    pub const NOW: NotificationQueuePostingStyle = NotificationQueuePostingStyle(3);
}

/// `Foundation.NSAffineTransform`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSAffineTransform",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsAffineTransform {
    pub(crate) absent: Absent,
}

impl Clone for NsAffineTransform {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAffineTransform {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSAffineTransform`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsAffineTransform> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsAffineTransform) -> bool {
        let _ = other;
        match self.absent {}
    }
}
