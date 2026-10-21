//! The checks a draft passes before it is kept, each a trait object of the one list.

use std::collections::HashSet;

use super::{Draft, Field, Problem, Track};

/// One check of a draft against the emails already kept.
trait Rule {
    fn check(&self, draft: &Draft, taken: &HashSet<String>) -> Option<Problem>;
}

/// Every problem of `draft`, in the order of the form's fields.
pub fn check(draft: &Draft, taken: &HashSet<String>) -> Vec<Problem> {
    let rules: [Box<dyn Rule>; 5] = [
        Box::new(NameGiven),
        Box::new(EmailShaped),
        Box::new(EmailFree),
        Box::new(TicketsInRange),
        Box::new(TrackKnown),
    ];
    rules
        .iter()
        .filter_map(|rule| rule.check(draft, taken))
        .collect()
}

fn problem(field: Field, message: &str) -> Problem {
    Problem {
        field,
        message: message.to_string(),
    }
}

struct NameGiven;

impl Rule for NameGiven {
    fn check(&self, draft: &Draft, _taken: &HashSet<String>) -> Option<Problem> {
        let name = draft.name.trim();
        if name.is_empty() {
            Some(problem(Field::Name, "Tell us your name."))
        } else if name.chars().count() > 40 {
            Some(problem(
                Field::Name,
                "A name of at most 40 characters, please.",
            ))
        } else {
            None
        }
    }
}

struct EmailShaped;

impl Rule for EmailShaped {
    fn check(&self, draft: &Draft, _taken: &HashSet<String>) -> Option<Problem> {
        let shaped = draft
            .email
            .trim()
            .split_once('@')
            .is_some_and(|(local, domain)| {
                !local.is_empty()
                    && !domain.contains('@')
                    && domain.split('.').count() >= 2
                    && domain.split('.').all(|part| !part.is_empty())
            });
        (!shaped).then(|| problem(Field::Email, "That is not an email address."))
    }
}

struct EmailFree;

impl Rule for EmailFree {
    fn check(&self, draft: &Draft, taken: &HashSet<String>) -> Option<Problem> {
        taken
            .contains(&draft.email.trim().to_lowercase())
            .then(|| problem(Field::Email, "That email is already signed up."))
    }
}

struct TicketsInRange;

impl Rule for TicketsInRange {
    fn check(&self, draft: &Draft, _taken: &HashSet<String>) -> Option<Problem> {
        match draft.tickets.trim().parse::<u8>() {
            Ok(1..=5) => None,
            Ok(_) => Some(problem(Field::Tickets, "Between 1 and 5 tickets.")),
            Err(error) => Some(problem(
                Field::Tickets,
                &format!("Not a number of tickets: {error}."),
            )),
        }
    }
}

struct TrackKnown;

impl Rule for TrackKnown {
    fn check(&self, draft: &Draft, _taken: &HashSet<String>) -> Option<Problem> {
        Track::parse(&draft.track)
            .is_none()
            .then(|| problem(Field::Track, "Pick a track."))
    }
}
