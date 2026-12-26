// An atomic, a `OnceLock` or a lock is lent by the thread that writes it first, and its value goes
// home with the news of that thread's call. A call of another thread, or a nested call, that lends
// it again while it is lent takes a loan of it first (`IslandCellAct.loan`) and gives it back as it
// ends, which sends it home where it was the last to reach it (`rydshift_island`'s
// `wire/cells/loans.rs`). A thread that finds it gone meanwhile waits until it is home.

extension LinkedSubject {
    /// Asks the island `act` of a cell another thread may reach: none where the loan is over,
    /// once the value is home. A cell is lent from when its call writes it, before the island has
    /// it, so one the island does not know is asked for again until it is there or home.
    func asked<Answer>(
        _ act: IslandCellAct, _ write: (inout IslandWriter) throws(Panic) -> Void,
        _ read: (inout IslandReader) throws(Panic) -> Answer
    ) -> Answer? {
        if Threads.current().id == lender, let answer = cells.acted(number, act, write, read) { return answer }
        while true {
            if Threads.current().id != lender, let answer = answered(act, write, read) { return answer }
            let gone = homing.locked { () -> Swift.Bool in
                if live { _ = homing.wait(seconds: 0, nanoseconds: 200_000) }
                return !live
            }
            if gone { return nil }
        }
    }

    /// Asks the island `act` from a thread other than the one that lent the cell: none where the
    /// island has no such cell now.
    private func answered<Answer>(
        _ act: IslandCellAct, _ write: (inout IslandWriter) throws(Panic) -> Void,
        _ read: (inout IslandReader) throws(Panic) -> Answer
    ) -> Answer? {
        cells.answered { () throws(Panic) -> Answer? in
            var writer = Island.begin()
            writer.number(number)
            writer.number(act.rawValue)
            try write(&writer)
            var reader = try Island.asked(cells.entries, writer) { cells.entries.cellAct() }
            guard try reader.tag(of: "whether a cell is lent") else { return nil }
            let answer = try read(&reader)
            try reader.finish()
            return answer
        }
    }

    /// Marks the value home, for any thread that waits for it.
    func homed() {
        homing.locked {
            live = false
            homing.notifyAll()
        }
    }

    /// Takes a loan of the cell for the call `current`'s thread is about to make, which gives it
    /// back as it ends; where the cell went home meanwhile, it is not lent anymore.
    func loaned(_ numbered: any NumberedCell, _ current: IslandCells) {
        // The island's whole answer is whether the cell is lent, which `asked` reads.
        let lent: Swift.Bool? = asked(.loan, { (_: inout IslandWriter) in }) { (_: inout IslandReader) in true }
        guard lent != nil else { return }
        // What the call changes may hold the cell, which comes back by its number.
        current.name(numbered, number)
        let depth = ThreadState.current.callingIsland
        current.loans.append((depth, { self.unloaned(numbered) }))
    }

    /// Gives back a loan, taking the value home where this was the last call to reach it.
    func unloaned(_ numbered: any NumberedCell) {
        let entries = cells.entries
        let number = self.number
        let cells = self.cells
        cells.answered { () throws(Panic) in
            var writer = Island.begin()
            writer.number(number)
            writer.number(IslandCellAct.unloan.rawValue)
            var reader = try Island.asked(entries, writer) { entries.cellAct() }
            guard try reader.tag(of: "whether a cell is lent"),
                try reader.tag(of: "whether a cell went home")
            else { return }
            guard try reader.number(UInt64.self) == number else {
                fatalError("rydshift: an island sent home another cell than the one whose loan ended")
            }
            // A thread that waits for it lends it again under the same number once it is home.
            cells.unlend(number)
            try numbered.home(&reader)
            try reader.finish()
        }
    }
}

extension IslandCells {
    /// Lets go of the cells that came home of the call before the one about to be made.
    static func begin() {
        let state = ThreadState.current
        guard state.callingIsland == 0 else { return }
        for cells in state.islandCells.values { cells.cameHome.removeAll() }
    }

    /// Gives back the loans taken for calls `depth` or deeper into islands, which are over.
    func unloan(from depth: Swift.Int) {
        guard !loans.isEmpty else { return }
        let ended = loans.filter { $0.depth >= depth }
        loans.removeAll { $0.depth >= depth }
        for loan in ended { loan.end() }
    }
}
