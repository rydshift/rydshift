//! A worker running a function of the crate, with typed messages both ways.

use rydshift_browser::Error;
use rydshift_browser::events::EventListener;
use rydshift_browser::sys::Global;
use rydshift_browser::worker::{Worker, WorkerScope};

/// What the page asks the worker.
pub enum Job {
    Sum(Vec<u32>),
    Echo(String),
}

/// What the worker answers.
pub struct Answer {
    pub asked: u32,
    pub text: String,
}

/// Runs in the worker: answers each job, until the page stops it.
pub fn answer(scope: WorkerScope<Job, Answer>) {
    let replying = scope.clone();
    let mut asked = 0_u32;
    scope
        .on_message(move |job| {
            asked = asked.saturating_add(1);
            let text = match job {
                Job::Sum(values) => values
                    .iter()
                    .copied()
                    .fold(0_u32, u32::saturating_add)
                    .to_string(),
                Job::Echo(text) => text,
            };
            replying.post(&Answer { asked, text });
        })
        .forget();
}

/// Spawns the worker, asks it to sum, and keeps the last answer's text in `last`.
pub fn ask(
    scope: &Global,
    last: std::rc::Rc<std::cell::RefCell<String>>,
) -> Result<(Worker<Job, Answer>, EventListener), Error> {
    let worker = Worker::spawn(scope, answer)?;
    let listener = worker.on_message(move |answer: Answer| *last.borrow_mut() = answer.text);
    worker.post(&Job::Sum(vec![1, 2, 3]));
    worker.post(&Job::Echo("hello".to_string()));
    Ok((worker, listener))
}
