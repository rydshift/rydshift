//! A conference sign-up: what the form is checked against, who is kept, and what is shown of
//! them. The page is wired in `form`.

mod form;
mod rules;

use std::collections::HashSet;
use std::fmt;

pub use form::wire;

/// A field of the form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Name,
    Email,
    Tickets,
    Track,
}

impl Field {
    pub const ALL: [Field; 4] = [Field::Name, Field::Email, Field::Tickets, Field::Track];

    /// The id of the field's input, and the start of the id of the slot its problems show in.
    pub fn id(self) -> &'static str {
        match self {
            Field::Name => "signup-name",
            Field::Email => "signup-email",
            Field::Tickets => "signup-tickets",
            Field::Track => "signup-track",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Track {
    Rust,
    Web,
    Tools,
}

impl Track {
    /// The track an option of the form's select stands for.
    pub fn parse(value: &str) -> Option<Track> {
        match value {
            "rust" => Some(Track::Rust),
            "web" => Some(Track::Web),
            "tools" => Some(Track::Tools),
            _ => None,
        }
    }
}

impl fmt::Display for Track {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Track::Rust => "Rust",
            Track::Web => "Web",
            Track::Tools => "Tools",
        };
        write!(formatter, "{name} track")
    }
}

/// Someone signed up.
pub struct Signup {
    name: String,
    email: String,
    tickets: u8,
    track: Track,
    newsletter: bool,
}

impl fmt::Display for Signup {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let plural = if self.tickets == 1 { "" } else { "s" };
        write!(
            formatter,
            "{} <{}>: {} ticket{plural} on the {}",
            self.name, self.email, self.tickets, self.track
        )?;
        if self.newsletter {
            write!(formatter, ", with the newsletter")?;
        }
        Ok(())
    }
}

/// What the form holds when it is sent, before anything is checked.
pub struct Draft {
    pub name: String,
    pub email: String,
    pub tickets: String,
    pub track: String,
    pub newsletter: bool,
}

/// A field that is not right, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub field: Field,
    pub message: String,
}

/// Everyone signed up so far.
#[derive(Default)]
pub struct Registry {
    signups: Vec<Signup>,
    emails: HashSet<String>,
}

impl Registry {
    /// Keeps `draft` as a sign-up, or says every field that is not right.
    pub fn register(&mut self, draft: &Draft) -> Result<&Signup, Vec<Problem>> {
        let problems = rules::check(draft, &self.emails);
        let (Ok(tickets), Some(track), true) = (
            draft.tickets.trim().parse::<u8>(),
            Track::parse(&draft.track),
            problems.is_empty(),
        ) else {
            return Err(problems);
        };
        let email = draft.email.trim().to_lowercase();
        self.emails.insert(email.clone());
        self.signups.push(Signup {
            name: draft.name.trim().to_string(),
            email,
            tickets,
            track,
            newsletter: draft.newsletter,
        });
        self.signups.last().ok_or_else(Vec::new)
    }

    /// How many have signed up, and for how many tickets.
    pub fn summary(&self) -> String {
        let tickets: u32 = self
            .signups
            .iter()
            .map(|signup| u32::from(signup.tickets))
            .sum();
        let plural = if tickets == 1 { "" } else { "s" };
        match self.signups.len() {
            0 => String::from("No one yet."),
            1 => format!("1 attendee, {tickets} ticket{plural}."),
            count => format!("{count} attendees, {tickets} ticket{plural}."),
        }
    }
}
