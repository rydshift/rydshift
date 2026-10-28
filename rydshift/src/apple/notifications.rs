//! A notification center's notifications of one name, each handed to a Rust closure on the main
//! thread until the guard `observe` gives is dropped, which stops the observer and drops the
//! closure. `RydshiftApple`'s `NotificationTarget` is what the center notifies.

use crate::apple::foundation::{Notification, NotificationCenter, NsNotificationName};
use crate::apple::host::MainThread;
use target::NotificationTarget;

/// The binding, in a module of its own: where its field is not seen, rustc does not take a value
/// of it for one that cannot exist, and the code after one for unreachable.
mod target {
    use std::marker::PhantomData;

    use crate::apple::foundation::{Notification, NotificationCenter, NsNotificationName};
    use crate::apple::host::{Absent, MainThread};

    /// What a center notifies: `RydshiftApple`'s object over the closure.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(class = "RydshiftApple.NotificationTarget", main_actor)
    )]
    pub(super) struct NotificationTarget {
        absent: Absent,
        local: PhantomData<*const ()>,
    }

    impl NotificationTarget {
        #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", callback = "main"))]
        pub(super) fn new(
            main: MainThread,
            action: Box<dyn FnMut(Notification)>,
        ) -> NotificationTarget {
            let _ = action;
            main.never()
        }

        #[cfg_attr(rydshift, rydshift_tool::apple(method = "observe(_:name:)"))]
        pub(super) fn observe(&self, center: &NotificationCenter, name: &NsNotificationName) {
            let _ = (center, name, self.local);
            match self.absent {}
        }

        #[cfg_attr(rydshift, rydshift_tool::apple(method = "stop(_:name:)"))]
        pub(super) fn stop(&self, center: &NotificationCenter, name: &NsNotificationName) {
            let _ = (center, name);
            match self.absent {}
        }
    }
}

/// While it lives, `center`'s notifications named `name` are handed to the closure `observe` was
/// handed.
pub struct Observer {
    target: NotificationTarget,
    center: NotificationCenter,
    name: NsNotificationName,
}

impl Drop for Observer {
    fn drop(&mut self) {
        self.target.stop(&self.center, &self.name);
    }
}

/// Calls `action` with each of `center`'s notifications named `name`, from any object, until the
/// guard is dropped. One posted on the main thread is handed over during the post; one posted on
/// another thread on the main thread, after what it was asked to run before.
pub fn observe(
    center: &NotificationCenter,
    name: &NsNotificationName,
    main: MainThread,
    action: Box<dyn FnMut(Notification)>,
) -> Observer {
    let target = NotificationTarget::new(main, action);
    target.observe(center, name);
    Observer {
        target,
        center: center.clone(),
        name: name.clone(),
    }
}
