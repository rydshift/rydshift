//! A notification center's notifications of one name, handed to a closure while its guard lives:
//! one posted on the main thread is handed over during the post, a notification of another name
//! is not, and once the guard is dropped the closure is dropped and handed nothing more.

use rydshift::apple::foundation::{NotificationCenter, NsNotificationName};
use rydshift::apple::host::{MainThread, Platform};
use rydshift::apple::notifications::observe;

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

/// The name of `noisy`, read through the whole value, so a closure that calls it captures all of it.
fn name(noisy: &Noisy) -> &'static str {
    noisy.0
}

pub fn main() {
    let (Some(platform), Some(main)) = (Platform::detect(), MainThread::detect()) else {
        return;
    };
    let center = NotificationCenter::default(platform);
    let watched = NsNotificationName::new(platform, "rydshift.fixtures.watched");
    let other = NsNotificationName::new(platform, "rydshift.fixtures.other");
    let held = Noisy("observer");
    let mut count = 0;
    let observer = observe(
        &center,
        &watched,
        main,
        Box::new(move |_notification| {
            count += 1;
            println!("{} {count}", name(&held));
        }),
    );
    center.post_name_object(&watched, None);
    println!("posted");
    center.post_name_object(&other, None);
    center.post_name_object(&watched, None);
    drop(observer);
    center.post_name_object(&watched, None);
    println!("done");
}
