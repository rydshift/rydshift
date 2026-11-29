//! Counting words in a worker, off the page's thread.

use rydshift::web::sys::HtmlInputElement;
use rydshift::web::worker::{Worker, WorkerScope};

use crate::page::{Page, PageError, show};

/// Runs in the worker: answers each text with how many words it has.
pub fn count_words(scope: WorkerScope<String, u32>) {
    let replying = scope.clone();
    scope
        .on_message(move |text: String| {
            let words = u32::try_from(text.split_whitespace().count()).unwrap_or(u32::MAX);
            replying.post(&words);
        })
        .forget();
}

pub fn wire(page: &Page) -> Result<(), PageError> {
    let input: HtmlInputElement = page.get("worker-text", "an <input>")?;
    let result = page.element("worker-result")?;
    // A closure a worker runs is written into the worker's module.
    let spawned = Worker::spawn(page.scope(), |scope: WorkerScope<String, u32>| {
        count_words(scope);
    });
    let worker: Worker<String, u32> = match spawned {
        Ok(worker) => worker,
        Err(error) => {
            show(
                &result,
                &format!("Worker: {}", rydshift::web::Error::from(error)),
            );
            return Ok(());
        }
    };
    let answered = result.clone();
    worker
        .on_message(move |words| {
            let plural = if words == 1 { "" } else { "s" };
            show(&answered, &format!("Worker counted {words} word{plural}"));
        })
        .forget();
    page.on_click("worker-count", move || {
        show(&result, "Worker: counting");
        worker.post(&input.value());
    })
}
