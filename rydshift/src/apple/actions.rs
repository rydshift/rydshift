//! A control's action, calling a Rust closure: `on_action` attaches it, and the guard it gives
//! keeps it attached until the guard is dropped, which detaches it and drops the closure. The
//! platform holds a control's target weakly, so the guard is what keeps it. Each framework has its
//! own, over its control type, which `RydshiftApple`'s `ActionTarget` of that framework takes.

/// The items of one framework's actions, over its control type.
macro_rules! actions {
    ($control:path) => {
        use crate::apple::host::MainThread;
        use target::ActionTarget;

        /// The binding, in a module of its own: where its field is not seen, rustc does not take a
        /// value of it for one that cannot exist, and the code after one for unreachable.
        mod target {
            use std::marker::PhantomData;

            use crate::apple::host::{Absent, MainThread};

            /// What a control sends its action to: `RydshiftApple`'s object over the closure.
            #[cfg_attr(
                rydshift,
                rydshift_tool::apple(class = "RydshiftApple.ActionTarget", main_actor)
            )]
            pub(super) struct ActionTarget {
                absent: Absent,
                local: PhantomData<*const ()>,
            }

            impl ActionTarget {
                #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", callback = "main"))]
                pub(super) fn new(main: MainThread, action: Box<dyn FnMut()>) -> ActionTarget {
                    let _ = action;
                    main.never()
                }

                #[cfg_attr(rydshift, rydshift_tool::apple(method = "attach(to:)"))]
                pub(super) fn attach(&self, control: &$control) {
                    let _ = (control, self.local);
                    match self.absent {}
                }

                #[cfg_attr(rydshift, rydshift_tool::apple(method = "detach(from:)"))]
                pub(super) fn detach(&self, control: &$control) {
                    let _ = control;
                    match self.absent {}
                }
            }
        }

        /// While it lives, `control` sends its action to the closure `on_action` was handed.
        pub struct Action {
            target: ActionTarget,
            control: $control,
        }

        impl Drop for Action {
            fn drop(&mut self) {
                self.target.detach(&self.control);
            }
        }

        /// Calls `action` each time `control` sends its action, until the guard is dropped.
        pub fn on_action(control: &$control, main: MainThread, action: Box<dyn FnMut()>) -> Action {
            let target = ActionTarget::new(main, action);
            target.attach(control);
            Action {
                target,
                control: control.clone(),
            }
        }
    };
}

/// AppKit's: an `NSControl`'s action.
#[cfg(feature = "appkit")]
pub mod appkit {
    actions!(crate::apple::appkit::NsControl);
}

/// UIKit's: a `UIControl`'s primary action.
#[cfg(feature = "uikit")]
pub mod uikit {
    actions!(crate::apple::uikit::UiControl);
}
