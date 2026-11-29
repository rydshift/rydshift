//! A scoped thread started by code of the main actor's, borrowing its locals mutably while the main
//! actor waits for it, which then calls a class of the main actor's.

use std::thread;

use rydshift::apple::foundation::UndoManager;
use rydshift::apple::host::MainThread;

pub fn main() {
    let Some(main) = MainThread::detect() else {
        return;
    };
    let mut counts = vec![1, 2, 3];
    let mut total = 0;
    thread::scope(|scope| {
        scope.spawn(|| {
            for count in &mut counts {
                *count *= 10;
            }
            total = counts.iter().sum::<i32>();
        });
    });
    println!("{counts:?} {total}");
    let manager = UndoManager::new(main);
    println!("{}", manager.grouping_level());
}
