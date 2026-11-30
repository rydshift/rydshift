//! A Rust value conforming to `NSWindowDelegate` through an adapter: closing the window asks it,
//! the window stays open while it says no, a requirement the impl writes is called from Rust as
//! any method is, and the value is dropped once Rust and AppKit let go of the adapter: AppKit keeps
//! the delegate it asked until the autorelease pool the entry runs in is drained, as it ends.

use rydshift::apple::appkit::{
    AnyNsWindowDelegate, NsApplication, NsWindow, NsWindowBackingStoreType, NsWindowDelegate,
    NsWindowStyleMask,
};
use rydshift::apple::core_graphics::{CgPoint, CgRect, CgSize};
use rydshift::apple::host::MainThread;

struct Keeper(&'static str);

impl Drop for Keeper {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

impl NsWindowDelegate for Keeper {
    fn window_should_close(&self, main: MainThread, sender: NsWindow) -> bool {
        let _ = main;
        println!("{} asked to close {}", self.0, sender.title());
        false
    }
}

fn closes<D: NsWindowDelegate>(main: MainThread, delegate: &D, window: NsWindow) -> bool {
    delegate.window_should_close(main, window)
}

pub fn main() {
    let Some(main) = MainThread::detect() else {
        return;
    };
    let _application = NsApplication::shared(main);
    let window = NsWindow::with_content_rect_style_mask_backing_defer(
        main,
        CgRect {
            origin: CgPoint { x: 0.0, y: 0.0 },
            size: CgSize {
                width: 200.0,
                height: 100.0,
            },
        },
        NsWindowStyleMask::TITLED | NsWindowStyleMask::CLOSABLE,
        NsWindowBackingStoreType::BUFFERED,
        false,
    );
    window.set_is_released_when_closed(false);
    window.set_title("Notes");
    let direct = Keeper("direct");
    println!("{}", direct.window_should_close(main, window.clone()));
    println!("{}", closes(main, &direct, window.clone()));
    {
        let delegate = AnyNsWindowDelegate::new(main, Keeper("keeper"));
        window.set_delegate(Some(&delegate));
        window.perform_close(None);
        window.perform_close(None);
        window.set_delegate(None);
    }
    println!("done");
}
