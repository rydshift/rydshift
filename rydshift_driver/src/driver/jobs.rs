//! How many jobs the driver runs at once beside cargo: as many as cargo runs, which
//! `CARGO_BUILD_JOBS` decides as cargo reads it, so a build held to a few jobs for its memory is
//! held to them everywhere.

use std::num::NonZeroUsize;

/// What cargo reads the number of its jobs from.
const JOBS_ENV: &str = "CARGO_BUILD_JOBS";

/// How many jobs to run at once.
pub(super) fn jobs() -> Result<NonZeroUsize, String> {
    let Some(value) = std::env::var_os(JOBS_ENV) else {
        return cores();
    };
    let text = value
        .to_str()
        .ok_or_else(|| "rydshift: CARGO_BUILD_JOBS is not UTF-8".to_string())?;
    jobs_of(text, cores)
}

/// The threads this machine runs, cargo's number of jobs where none is set.
fn cores() -> Result<NonZeroUsize, String> {
    std::thread::available_parallelism().map_err(|error| {
        format!("rydshift: cannot read how many threads this machine runs: {error}")
    })
}

/// The jobs `text` says, as cargo reads it: a count, `default`, or a negative count of cores
/// left free, never fewer than one.
fn jobs_of(
    text: &str,
    cores: impl FnOnce() -> Result<NonZeroUsize, String>,
) -> Result<NonZeroUsize, String> {
    if text == "default" {
        return cores();
    }
    let count: i64 = text.parse().map_err(|error| {
        format!("rydshift: CARGO_BUILD_JOBS is `{text}`, not a number of jobs: {error}")
    })?;
    match usize::try_from(count) {
        Ok(count) => NonZeroUsize::new(count).ok_or_else(|| {
            "rydshift: CARGO_BUILD_JOBS is 0, and cargo runs no job at 0".to_string()
        }),
        Err(_negative) => {
            let left_free = usize::try_from(count.unsigned_abs()).unwrap_or(usize::MAX);
            let running = cores()?.get().saturating_sub(left_free);
            Ok(NonZeroUsize::new(running).unwrap_or(NonZeroUsize::MIN))
        }
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroUsize;

    use super::jobs_of;

    fn eight() -> Result<NonZeroUsize, String> {
        NonZeroUsize::new(8).ok_or_else(|| "eight is not zero".to_string())
    }

    #[test]
    fn jobs_are_read_as_cargo_reads_them() -> Result<(), String> {
        assert_eq!(jobs_of("1", eight)?.get(), 1);
        assert_eq!(jobs_of("12", eight)?.get(), 12);
        assert_eq!(jobs_of("default", eight)?.get(), 8);
        assert_eq!(jobs_of("-2", eight)?.get(), 6);
        assert_eq!(jobs_of("-8", eight)?.get(), 1);
        assert_eq!(jobs_of("-100", eight)?.get(), 1);
        Ok(())
    }

    #[test]
    fn no_job_or_no_number_is_refused() {
        assert!(jobs_of("0", eight).is_err());
        assert!(jobs_of("many", eight).is_err());
        assert!(jobs_of("", eight).is_err());
    }
}
