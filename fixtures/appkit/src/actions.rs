//! A control's action calling a Rust closure while its guard lives: a click sends it, and once the
//! guard is dropped the control sends it nowhere and the closure is dropped.

use rydshift::apple::actions::appkit::on_action;
use rydshift::apple::appkit::{NsApplication, NsButton};
use rydshift::apple::host::MainThread;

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
    let Some(main) = MainThread::detect() else {
        return;
    };
    // An action is sent through the application, which a program makes once.
    let _application = NsApplication::shared(main);
    let button = NsButton::new(main);
    button.set_title("Count");
    let held = Noisy("action");
    let mut clicks = 0;
    let action = on_action(
        &button.as_ns_control(),
        main,
        Box::new(move || {
            clicks += 1;
            println!("{} {clicks}", name(&held));
        }),
    );
    button.as_ns_control().perform_click(None);
    button.as_ns_control().perform_click(None);
    println!("{}", button.title());
    drop(action);
    button.as_ns_control().perform_click(None);
    println!("done");
}
