//! What the code handing a view registered the crossing of, recorded while it registers them, so
//! the witnesses it hands that cross between two forms by what it registered
//! (`forwarder/converted.rs`) are proved, as they are written, to reach a crossing: a pair of
//! forms is crossed where the two are the same type, or where the code registered the crossing of
//! the two. A witness written before the code registers, as a trait object's impl's is, leaves
//! each pair it needs to be proved once the code has registered.

use rydshift_ir::symbol::SpanId;

use crate::SwiftCodegen;
use crate::swift::Type as SwiftType;

/// What a converted forwarder crosses a value between, and what the code handing a view
/// registers the crossing of: the type crossed from, and the type crossed to.
pub(crate) type FormPair = (SwiftType, SwiftType);

/// What the module knows of the crossings the code handing a view registers.
#[derive(Default)]
pub(crate) struct Crossings {
    /// What the code handing a view registered, while it registers or while the witnesses it
    /// hands are written: none otherwise.
    registered: Option<Vec<FormPair>>,
    /// Each pair a witness written before the code registers needs, and where it is needed,
    /// while such a witness is written.
    deferred: Option<Vec<(FormPair, SpanId)>>,
}

/// What a converted forwarder reaches where the code handing the view registered no crossing of
/// the two forms it crosses between.
const UNREGISTERED: &str = "rydshift: a converted forwarder handed a pair of forms the code handing the view registered no crossing of";

impl SwiftCodegen<'_> {
    /// Starts recording what the code handing a view registers, giving back what was known
    /// before, which `recorded_crossings` restores.
    pub(crate) fn recording_crossings(&self) -> Option<Vec<FormPair>> {
        self.crossings.borrow_mut().registered.replace(Vec::new())
    }

    /// What was registered since `recording_crossings` gave back `saved`, which is known again.
    pub(crate) fn recorded_crossings(&self, saved: Option<Vec<FormPair>>) -> Vec<FormPair> {
        let mut crossings = self.crossings.borrow_mut();
        // Nothing recorded is nothing registered.
        std::mem::replace(&mut crossings.registered, saved).unwrap_or_default()
    }

    /// Records the crossing of `from` to `to`, which the code handing a view registers, where
    /// the module records them.
    pub(crate) fn record_crossing(&self, from: &SwiftType, to: &SwiftType) {
        if let Some(registered) = self.crossings.borrow_mut().registered.as_mut() {
            registered.push((from.clone(), to.clone()));
        }
    }

    /// Whether the code handing a view registered the crossing of `from` to `to` as far as the
    /// module has recorded it.
    pub(crate) fn crossing_recorded(&self, from: &SwiftType, to: &SwiftType) -> bool {
        self.crossings
            .borrow()
            .registered
            .as_ref()
            .is_some_and(|registered| {
                registered
                    .iter()
                    .any(|(known_from, known_to)| known_from == from && known_to == to)
            })
    }

    /// What `write` makes, written knowing `registered`, what the code handing the view
    /// registered.
    pub(crate) fn with_registered<Written>(
        &self,
        registered: &[FormPair],
        write: impl FnOnce() -> Written,
    ) -> Written {
        let saved = self
            .crossings
            .borrow_mut()
            .registered
            .replace(registered.to_vec());
        let written = write();
        self.crossings.borrow_mut().registered = saved;
        written
    }

    /// Starts deferring each pair a witness written before the code handing a view registers
    /// needs, giving back what was deferred before, which `deferred_crossings` restores.
    pub(crate) fn deferring_crossings(&self) -> Option<Vec<(FormPair, SpanId)>> {
        self.crossings.borrow_mut().deferred.replace(Vec::new())
    }

    /// Each pair deferred since `deferring_crossings` gave back `saved`, which is deferred again.
    pub(crate) fn deferred_crossings(
        &self,
        saved: Option<Vec<(FormPair, SpanId)>>,
    ) -> Vec<(FormPair, SpanId)> {
        let mut crossings = self.crossings.borrow_mut();
        // Nothing deferred is nothing needed.
        std::mem::replace(&mut crossings.deferred, saved).unwrap_or_default()
    }

    /// Whether each of `needed`, deferred as a witness was written, is among `registered`, what
    /// the code handing the view then registered, reported where it is needed otherwise.
    pub(crate) fn proved_deferred(
        &self,
        needed: &[(FormPair, SpanId)],
        registered: &[FormPair],
    ) -> Option<()> {
        let mut proved = true;
        for (pair, place) in needed {
            if !registered.contains(pair) {
                self.error(*place, UNREGISTERED);
                proved = false;
            }
        }
        proved.then_some(())
    }

    /// Whether a converted forwarder may cross a value between `form` and `other` each way: the
    /// same type, or two whose crossing each way the code handing the view registered, or, where
    /// the witness is written before it registers, deferred until it has. Reported at `place`
    /// otherwise.
    pub(crate) fn crossing_proved(
        &self,
        (form, other): (&SwiftType, &SwiftType),
        place: SpanId,
    ) -> Option<()> {
        if form == other {
            return Some(());
        }
        let mut proved = true;
        for (from, to) in [(form, other), (other, form)] {
            if self.crossing_recorded(from, to) {
                continue;
            }
            let deferred = match self.crossings.borrow_mut().deferred.as_mut() {
                Some(deferred) => {
                    deferred.push(((from.clone(), to.clone()), place));
                    true
                }
                None => false,
            };
            if !deferred {
                self.error(place, UNREGISTERED);
                proved = false;
            }
        }
        proved.then_some(())
    }
}
