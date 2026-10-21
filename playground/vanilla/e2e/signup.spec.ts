/**
 * Playwright E2E tests for the vanilla playground's sign-up form: a form the Rust crate handles
 * on submit, checking it with its own rules and listing who signed up.
 */
import { expect, type Page, test } from "@playwright/test";

/** The sign-up card's controls, found as a person finds them: by their labels. */
function form(page: Page) {
	const card = page.locator(".card", { has: page.locator("#signup-form") });
	return {
		name: card.getByLabel("Name"),
		email: card.getByLabel("Email"),
		tickets: card.getByLabel("Tickets"),
		track: card.getByLabel("Track"),
		newsletter: card.getByLabel("Send me the newsletter"),
		submit: card.getByRole("button", { name: "Sign up" }),
		status: page.locator("#signup-status"),
		summary: page.locator("#signup-summary"),
		attendees: page.locator("#signup-attendees li"),
		error: (field: string) => page.locator(`#signup-${field}-error`),
	};
}

test.describe("Sign-up form", () => {
	test.beforeEach(async ({ page }) => {
		await page.goto("/");
		await expect(form(page).summary).toHaveText("No one yet.");
	});

	test("an empty form is refused field by field, and the page stays", async ({ page }) => {
		const signup = form(page);
		await signup.tickets.fill("");
		await signup.submit.click();

		await expect(signup.status).toHaveText("4 fields to fix.");
		await expect(signup.status).toHaveClass("result error");
		await expect(signup.error("name")).toHaveText("Tell us your name.");
		await expect(signup.error("email")).toHaveText("That is not an email address.");
		await expect(signup.error("tickets")).toHaveText("Not a number of tickets: cannot parse integer from empty string.");
		await expect(signup.error("track")).toHaveText("Pick a track.");
		await expect(signup.attendees).toHaveCount(0);
		// The program handled the submit: nothing was sent, so the address has no query.
		expect(new URL(page.url()).search).toBe("");
	});

	test("tickets are read as Rust reads a u8", async ({ page }) => {
		const signup = form(page);
		await signup.name.fill("Ferris");
		await signup.email.fill("ferris@rust-lang.org");
		await signup.track.selectOption({ label: "Rust" });

		const cases: [string, string][] = [
			["300", "Not a number of tickets: number too large to fit in target type."],
			["-1", "Not a number of tickets: invalid digit found in string."],
			["two", "Not a number of tickets: invalid digit found in string."],
			["0", "Between 1 and 5 tickets."],
			["6", "Between 1 and 5 tickets."],
		];
		for (const [tickets, message] of cases) {
			await signup.tickets.fill(tickets);
			await signup.submit.click();
			await expect(signup.error("tickets")).toHaveText(message);
			await expect(signup.status).toHaveText("1 field to fix.");
		}
		await expect(signup.error("name")).toHaveText("");
		await expect(signup.attendees).toHaveCount(0);
	});

	test("a valid sign-up is listed, and the form is cleared for the next", async ({ page }) => {
		const signup = form(page);
		await signup.name.fill("  Ferris Crab  ");
		await signup.email.fill("Ferris@Rust-Lang.org");
		await signup.tickets.fill(" 2 ");
		await signup.track.selectOption({ label: "Tools" });
		await signup.newsletter.check();
		await signup.submit.click();

		await expect(signup.status).toHaveText("Welcome, Ferris Crab!");
		await expect(signup.status).toHaveClass("result success");
		await expect(signup.attendees).toHaveText([
			"Ferris Crab <ferris@rust-lang.org>: 2 tickets on the Tools track, with the newsletter",
		]);
		await expect(signup.summary).toHaveText("1 attendee, 2 tickets.");
		for (const field of ["name", "email", "tickets", "track"]) {
			await expect(signup.error(field)).toHaveText("");
		}
		await expect(signup.name).toHaveValue("");
		await expect(signup.email).toHaveValue("");
		await expect(signup.tickets).toHaveValue("1");
		await expect(signup.track).toHaveValue("");
		await expect(signup.newsletter).not.toBeChecked();
	});

	test("an email is signed up once, whatever its case", async ({ page }) => {
		const signup = form(page);
		await signup.name.fill("Ferris");
		await signup.email.fill("ferris@rust-lang.org");
		await signup.track.selectOption({ label: "Rust" });
		await signup.submit.click();
		await expect(signup.summary).toHaveText("1 attendee, 1 ticket.");

		await signup.name.fill("Not Ferris");
		await signup.email.fill("FERRIS@rust-lang.org");
		await signup.track.selectOption({ label: "Web" });
		await signup.submit.click();
		await expect(signup.error("email")).toHaveText("That email is already signed up.");
		await expect(signup.status).toHaveText("1 field to fix.");
		await expect(signup.summary).toHaveText("1 attendee, 1 ticket.");

		await signup.email.fill("corro@rust-lang.org");
		await signup.tickets.fill("3");
		// Enter in a field sends the form as the button does.
		await signup.tickets.press("Enter");
		await expect(signup.status).toHaveText("Welcome, Not Ferris!");
		await expect(signup.attendees).toHaveText([
			"Ferris <ferris@rust-lang.org>: 1 ticket on the Rust track",
			"Not Ferris <corro@rust-lang.org>: 3 tickets on the Web track",
		]);
		await expect(signup.summary).toHaveText("2 attendees, 4 tickets.");
	});
});
