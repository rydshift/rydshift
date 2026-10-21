//! The sign-up card: its form sent to the registry, and what the registry answers shown.

use std::cell::RefCell;
use std::rc::Rc;

use rydshift_browser::Error;
use rydshift_browser::events::EventListener;
use rydshift_browser::sys::{
    Document, Element, HtmlFormElement, HtmlInputElement, HtmlSelectElement,
};

use super::{Draft, Field, Problem, Registry};
use crate::page::{Page, PageError, show};

const INPUT: &str = "an <input>";

/// The form and what shows its outcome.
struct Form {
    document: Document,
    form: HtmlFormElement,
    name: HtmlInputElement,
    email: HtmlInputElement,
    tickets: HtmlInputElement,
    track: HtmlSelectElement,
    newsletter: HtmlInputElement,
    status: Element,
    attendees: Element,
    summary: Element,
}

pub fn wire(page: &Page) -> Result<(), PageError> {
    let form = Form {
        document: page.document.clone(),
        form: page.get("signup-form", "a <form>")?,
        name: page.get(Field::Name.id(), INPUT)?,
        email: page.get(Field::Email.id(), INPUT)?,
        tickets: page.get(Field::Tickets.id(), INPUT)?,
        track: page.get(Field::Track.id(), "a <select>")?,
        newsletter: page.get("signup-newsletter", INPUT)?,
        status: page.element("signup-status")?,
        attendees: page.element("signup-attendees")?,
        summary: page.element("signup-summary")?,
    };
    let registry = Rc::new(RefCell::new(Registry::default()));
    show(&form.summary, &registry.borrow().summary());
    let target = form.form.clone();
    EventListener::new(&target, "submit", move |event| {
        // The form is the program's to handle: the page stays where it is.
        event.prevent_default();
        form.submitted(&mut registry.borrow_mut());
    })
    .forget();
    Ok(())
}

impl Form {
    fn draft(&self) -> Draft {
        Draft {
            name: self.name.value(),
            email: self.email.value(),
            tickets: self.tickets.value(),
            track: self.track.value(),
            newsletter: self.newsletter.checked(),
        }
    }

    fn submitted(&self, registry: &mut Registry) {
        match registry.register(&self.draft()) {
            Ok(signup) => {
                self.show_problems(&[]);
                self.listed(&signup.to_string());
                self.reported("result success", &format!("Welcome, {}!", signup.name));
                self.form.reset();
            }
            Err(problems) => {
                self.show_problems(&problems);
                let plural = if problems.len() == 1 { "" } else { "s" };
                self.reported(
                    "result error",
                    &format!("{} field{plural} to fix.", problems.len()),
                );
            }
        }
        show(&self.summary, &registry.summary());
    }

    /// Shows each field's problems beside it, and clears the slots of fields without any.
    fn show_problems(&self, problems: &[Problem]) {
        for field in Field::ALL {
            let slot = format!("{}-error", field.id());
            let Some(slot) = self.document.get_element_by_id(&slot) else {
                self.reported("result error", &format!("The page has no `#{slot}`."));
                continue;
            };
            let messages: Vec<&str> = problems
                .iter()
                .filter(|problem| problem.field == field)
                .map(|problem| problem.message.as_str())
                .collect();
            show(&slot, &messages.join(" "));
        }
    }

    /// Adds `line` to the list of attendees.
    fn listed(&self, line: &str) {
        let item = match self.document.create_element("li") {
            Ok(item) => item,
            Err(error) => {
                self.reported(
                    "result error",
                    &format!("Could not list the sign-up: {}", Error::from(error)),
                );
                return;
            }
        };
        show(&item, line);
        if let Err(error) = self.attendees.append_child(&item) {
            self.reported(
                "result error",
                &format!("Could not list the sign-up: {}", Error::from(error)),
            );
        }
    }

    fn reported(&self, class: &str, text: &str) {
        self.status.set_class_name(class);
        show(&self.status, text);
    }
}
