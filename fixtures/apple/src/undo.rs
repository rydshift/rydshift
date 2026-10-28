//! A class of the main actor, made with the proof that the code runs there.

use rydshift::apple::foundation::UndoManager;
use rydshift::apple::host::MainThread;

pub fn main() {
    let Some(main) = MainThread::detect() else {
        return;
    };
    let manager = UndoManager::new(main);
    println!("{}", manager.grouping_level());
    manager.begin_undo_grouping();
    println!("{}", manager.grouping_level());
    manager.end_undo_grouping();
    println!("{} {}", manager.grouping_level(), manager.can_undo());
}
