//! Summing with threads. A thread is waited for, which a page's main thread may not do, so the
//! threads run in a worker; on the page's own thread the island stops where it would wait.

use std::thread;

use rydshift::web::sys::HtmlInputElement;
use rydshift::web::worker::{Worker, WorkerScope};

use crate::page::{Page, PageError, show};

/// The sum of the squares of `1..=count`, each quarter of them from a thread of its own.
pub fn squares_in_threads(count: u32) -> u64 {
    let count = u64::from(count);
    let quarter = count.div_ceil(4);
    thread::scope(|scope| {
        let parts: Vec<_> = (0..4_u64)
            .map(|part| {
                scope.spawn(move || {
                    let end = count.min((part + 1) * quarter);
                    (part * quarter + 1..=end)
                        .map(|value| value * value)
                        .sum::<u64>()
                })
            })
            .collect();
        parts.into_iter().map(|part| part.join().unwrap_or(0)).sum()
    })
}

/// Runs in the worker: answers each count with the sum of the squares up to it.
pub fn sum_squares(scope: WorkerScope<u32, u64>) {
    let replying = scope.clone();
    scope
        .on_message(move |count: u32| replying.post(&squares_in_threads(count)))
        .forget();
}

/// The count in the page's field, or why there is none.
fn count(input: &HtmlInputElement) -> Result<u32, String> {
    let text = input.value();
    text.trim()
        .parse()
        .map_err(|_| format!("{text:?} is not a count"))
}

pub fn wire(page: &Page) -> Result<(), PageError> {
    let input: HtmlInputElement = page.get("threads-count", "an <input>")?;
    let result = page.element("threads-result")?;
    let worker: Worker<u32, u64> = match Worker::spawn(page.scope(), sum_squares) {
        Ok(worker) => worker,
        Err(error) => {
            show(
                &result,
                &format!("Threads: {}", rydshift::web::Error::from(error)),
            );
            return Ok(());
        }
    };
    let answered = result.clone();
    worker
        .on_message(move |sum| show(&answered, &format!("Threads summed {sum}")))
        .forget();
    let asked = input.clone();
    let shown = result.clone();
    page.on_click("threads-sum", move || match count(&asked) {
        Ok(count) => {
            show(&shown, "Threads: summing");
            worker.post(&count);
        }
        Err(error) => show(&shown, &format!("Threads: {error}")),
    })?;
    page.on_click("threads-on-page", move || match count(&input) {
        Ok(count) => show(
            &result,
            &format!("On the page: {}", squares_in_threads(count)),
        ),
        Err(error) => show(&result, &format!("Threads: {error}")),
    })
}
