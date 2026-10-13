//! A bounded pool: independent jobs run on a fixed number of threads and their results come
//! back in the order the jobs were given.

use std::sync::Mutex;
use std::thread;

use super::arguments::RunnerError;

pub(super) fn run_in_pool<Job, Output>(
    jobs: Vec<Job>,
    workers: usize,
    run: impl Fn(Job) -> Output + Sync,
) -> Result<Vec<Output>, RunnerError>
where
    Job: Send,
    Output: Send,
{
    let queue = Mutex::new(jobs.into_iter().enumerate());
    let take = || match queue.lock() {
        Ok(mut pending) => pending.next(),
        // A worker that panicked while taking a job left the queue itself intact.
        Err(poisoned) => poisoned.into_inner().next(),
    };
    let mut finished = thread::scope(|scope| {
        let handles: Vec<_> = (0..workers.max(1))
            .map(|_| {
                scope.spawn(|| {
                    let mut outputs = Vec::new();
                    while let Some((index, job)) = take() {
                        outputs.push((index, run(job)));
                    }
                    outputs
                })
            })
            .collect();
        let mut finished = Vec::new();
        for handle in handles {
            match handle.join() {
                Ok(outputs) => finished.extend(outputs),
                Err(_) => {
                    return Err(RunnerError::Message(
                        "a worker thread terminated unexpectedly".to_owned(),
                    ));
                }
            }
        }
        Ok(finished)
    })?;
    finished.sort_by_key(|(index, _)| *index);
    Ok(finished.into_iter().map(|(_, output)| output).collect())
}

#[cfg(test)]
mod tests {
    use super::run_in_pool;

    #[test]
    fn results_come_back_in_the_order_of_the_jobs() {
        let jobs: Vec<u64> = (0..64).collect();
        let doubled = run_in_pool(jobs, 8, |job| {
            // Later jobs finish first.
            std::thread::sleep(std::time::Duration::from_millis(64 - job));
            job * 2
        });
        assert_eq!(
            doubled.ok(),
            Some((0..64).map(|job| job * 2).collect::<Vec<u64>>())
        );
    }

    #[test]
    fn no_workers_still_runs_every_job() {
        assert_eq!(
            run_in_pool(vec![1, 2, 3], 0, |job| job + 1).ok(),
            Some(vec![2, 3, 4])
        );
    }
}
