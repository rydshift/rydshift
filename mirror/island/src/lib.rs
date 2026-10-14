//! What a crate with islands stands on. `support` is not used as a dependency: its source is
//! injected into the crate an island is compiled from. Here it is a module so that it is
//! compiled and tested on its own.

pub mod support;

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::hint::black_box;
    use std::panic;
    use std::str::Utf8Error;

    use super::support::{
        __rydshift_message, __rydshift_message_length, __rydshift_outcome, FAILED, PANICKED,
        RETURNED, guarded,
    };

    thread_local! {
        static DROPPED: Cell<u32> = const { Cell::new(0) };
    }

    /// Counts its own drop, to tell whether a panic unwound through the frame that held it.
    struct Guard;

    impl Drop for Guard {
        fn drop(&mut self) {
            DROPPED.with(|dropped| dropped.set(dropped.get() + 1));
        }
    }

    /// How the last call ended and its message, read the way the host reads them.
    fn outcome() -> (u32, Result<String, Utf8Error>) {
        let pointer = __rydshift_message();
        if pointer.is_null() {
            return (__rydshift_outcome(), Ok(String::new()));
        }
        // SAFETY: the island says its message is this many bytes at `pointer` and keeps them
        // there until the next call into it, and none is made before they are copied.
        let bytes = unsafe { std::slice::from_raw_parts(pointer, __rydshift_message_length()) };
        (
            __rydshift_outcome(),
            std::str::from_utf8(bytes).map(str::to_owned),
        )
    }

    fn panicked(message: &str) -> (u32, Result<String, Utf8Error>) {
        (PANICKED, Ok(message.to_owned()))
    }

    #[test]
    fn a_call_that_returns_gives_its_value_and_no_message() {
        assert_eq!(guarded(|| 40 + black_box(2)), 42);
        assert_eq!(outcome(), (RETURNED, Ok(String::new())));
        assert_eq!(__rydshift_message_length(), 0);
    }

    #[test]
    fn a_panic_is_caught_with_its_message_and_the_value_means_nothing() {
        assert_eq!(guarded(|| 100 / black_box(0)), 0);
        assert_eq!(outcome(), panicked("attempt to divide by zero"));
    }

    #[test]
    fn a_formatted_message_is_kept_whole() {
        guarded(|| assert!(black_box(false), "width {} of {}", 7, "a row"));
        assert_eq!(outcome(), panicked("width 7 of a row"));
    }

    #[test]
    fn a_panic_runs_the_destructors_it_unwinds_through() {
        let before = DROPPED.with(Cell::get);
        guarded(|| {
            let _guard = Guard;
            100 / black_box(0)
        });
        assert_eq!(DROPPED.with(Cell::get), before + 1);
    }

    #[test]
    fn the_outcome_is_of_the_last_call_only() {
        guarded(|| 100 / black_box(0));
        assert_eq!(outcome().0, PANICKED);
        assert_eq!(guarded(|| black_box(5)), 5);
        assert_eq!(outcome(), (RETURNED, Ok(String::new())));
        guarded(|| 100 / black_box(0));
        guarded(|| assert!(black_box(false), "the second"));
        assert_eq!(outcome(), panicked("the second"));
    }

    #[test]
    fn a_panic_the_island_catches_itself_is_not_the_call_panicking() {
        let caught = guarded(|| {
            let inner = panic::catch_unwind(|| 100 / black_box(0));
            i32::from(inner.is_err())
        });
        assert_eq!(caught, 1);
        assert_eq!(outcome(), (RETURNED, Ok(String::new())));
    }

    #[test]
    fn the_panic_that_ends_a_call_is_reported_and_not_one_caught_before_it() {
        guarded(|| -> u8 {
            let caught = panic::catch_unwind(|| 100 / black_box(0));
            assert!(caught.is_err());
            panic::resume_unwind(Box::new("the second"))
        });
        assert_eq!(outcome(), panicked("the second"));
    }

    #[test]
    fn a_panic_raised_past_the_hook_is_reported_by_its_payload() {
        guarded(|| -> u8 { panic::resume_unwind(Box::new("resumed")) });
        assert_eq!(outcome(), panicked("resumed"));
        guarded(|| -> u8 { panic::resume_unwind(Box::new(String::from("resumed, owned"))) });
        assert_eq!(outcome(), panicked("resumed, owned"));
        guarded(|| -> u8 { panic::resume_unwind(Box::new(7_u8)) });
        assert_eq!(outcome(), panicked("Box<dyn Any>"));
    }

    #[test]
    fn the_three_outcomes_are_told_apart() {
        assert_ne!(RETURNED, PANICKED);
        assert_ne!(PANICKED, FAILED);
        assert_ne!(RETURNED, FAILED);
    }
}
