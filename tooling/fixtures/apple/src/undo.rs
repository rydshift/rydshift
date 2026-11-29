//! A class of the main actor, made with the proof that the code runs there.

use rydshift::apple::foundation::UndoManager;
use rydshift::apple::host::MainThread;

fn undoes() -> u32 {
    let Some(main) = MainThread::detect() else {
        return 0;
    };
    u32::from(UndoManager::new(main).can_undo())
}

/// A static whose value names code of the main actor's is initialized there.
pub static UNDOES: fn() -> u32 = undoes;

/// Swift may send the handle, while every operation on it stays on the main actor.
struct SendableUndo(UndoManager);

unsafe impl Send for SendableUndo {}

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
    println!("{}", UNDOES());
    let sendable = SendableUndo(UndoManager::new(main));
    println!("{}", sendable.0.can_undo());
}
