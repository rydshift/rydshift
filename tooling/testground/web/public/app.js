// The page is wired by the Rust crate's `start`. What stays here: the self-tests, which call
// the generated functions from JavaScript, and a handler that shows a panic in the island as text.
import { Counter, checksum, byteAt, byteCounts, apiMessage, divided, GREETING, start, Tally } from "../generated/lib.js";

start();

const tests = [
	["checksum('hello') in the island", () => checksum("hello") === 1335831723],
	["byteAt('abc', 1) in the island", () => byteAt("abc", 1) === 98],
	["GREETING re-exported of a dependency", () => GREETING() === "hello"],
	["divided(9, 2) re-exported under a name of its own", () => divided(9, 2) === 4],
	["Tally re-exported with its functions", () => {
		const tally = Tally.make();
		Tally.bump(tally);
		return Tally.bump(tally) === 2;
	}],
];

/** Each test's outcome, and the counts. */
function runTests() {
	const outcomes = tests.map(([name, test]) => {
		try {
			return test() ? { name, passed: true } : { name, passed: false, reason: "" };
		} catch (error) {
			return { name, passed: false, reason: ` - ${error.message}` };
		}
	});
	const passed = outcomes.filter((outcome) => outcome.passed).length;
	return { outcomes, passed, failed: outcomes.length - passed };
}

window.__rydshiftTests = { Counter, checksum, byteAt, byteCounts, runTests };

const element = (id) => document.getElementById(id);

element("island-byte").onclick = () => {
	const index = parseInt(element("island-index").value);
	try {
		element("island-byte-result").textContent = `Byte: ${byteAt(element("island-text").value, index)}`;
	} catch (error) {
		// A panic in the island arrives here as the panic it is.
		element("island-byte-result").textContent = `Panicked: ${error.message}`;
	}
};

// An `async fn` of the crate gives this script a promise, which the runtime drives.
element("promise-run").onclick = async () => {
	element("promise-result").textContent = `Awaited: ${await apiMessage()}`;
};
element("promise-method").onclick = async () => {
	const counter = Counter.withValue(7);
	const reported = Counter.reported(counter);
	element("promise-result").textContent = `${reported instanceof Promise ? "Promise" : "?"}: ${await reported}`;
};

const { outcomes, passed, failed } = runTests();
element("test-results").innerHTML = outcomes
	.map((outcome) =>
		outcome.passed
			? `<div class="success">passed: ${outcome.name}</div>`
			: `<div class="error">failed: ${outcome.name}${outcome.reason}</div>`
	)
	.join("") + `<div><strong>${passed} passed, ${failed} failed</strong></div>`;
