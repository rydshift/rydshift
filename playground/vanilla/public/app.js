// The page is wired by the Rust crate's `start`. What stays here: the self-tests, which call
// the generated functions from JavaScript, and a handler that shows a panic in the island as text.
import { User, Counter, add, multiply, factorial, isEven, greet, checksum, byteAt, byteCounts, apiMessage, start } from "../generated/lib.js";

start();

const tests = [
	["User.make creates user", () => User.make(1, "Test", "test@test.com").name === "Test"],
	["User.isActive returns true for new user", () => User.isActive(User.make(1, "A", "a@a.com"))],
	["Counter starts at 0", () => Counter.get(Counter.make()) === 0],
	["Counter.increment works", () => {
		const counter = Counter.make();
		Counter.increment(counter);
		return Counter.get(counter) === 1;
	}],
	["add(2,3) = 5", () => add(2, 3) === 5],
	["multiply(4,5) = 20", () => multiply(4, 5) === 20],
	["factorial(5) = 120", () => factorial(5) === 120],
	["isEven(4) = true", () => isEven(4)],
	["isEven(3) = false", () => !isEven(3)],
	["greet('World')", () => greet("World") === "Hello, World!"],
	["checksum('hello') in the island", () => checksum("hello") === 1335831723],
	["byteAt('abc', 1) in the island", () => byteAt("abc", 1) === 98],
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

window.__rydshiftTests = { User, Counter, add, multiply, factorial, isEven, greet, checksum, byteAt, byteCounts, runTests };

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
