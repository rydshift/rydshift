# Rydshift Parity Test Results

Generated: 2025-12-03T17:02:55.298Z

## Summary

| Metric | Value |
|--------|-------|
| Mode | Dual Execution (Rust WASM + JavaScript) |
| Total Tests | 136 |
| Passed | 109 ✅ |
| Failed | 27 ❌ |
| Skipped | 13 ⏭️ |
| Pass Rate | 80.1% |

## Module Results

| Module | Total | Passed | Failed | Skipped | Status |
|--------|-------|--------|--------|---------|--------|
| mathematical_operations | 29 | 29 | 0 | 0 | ✅ Pass |
| option_types | 15 | 13 | 2 | 0 | ⚠️ Partial |
| result_types | 14 | 12 | 2 | 7 | ⚠️ Partial |
| match_expressions | 18 | 18 | 0 | 0 | ✅ Pass |
| shadowing_test | 10 | 10 | 0 | 4 | ✅ Pass |
| console_test | 8 | 0 | 8 | 0 | ❌ Fail |
| advanced_features | 20 | 12 | 8 | 1 | ⚠️ Partial |
| closure_types_test | 3 | 1 | 2 | 1 | ⚠️ Partial |
| parameter_destructuring | 5 | 3 | 2 | 0 | ⚠️ Partial |
| simple_functions | 10 | 10 | 0 | 0 | ✅ Pass |
| test_macros | 4 | 1 | 3 | 0 | ⚠️ Partial |

## Detailed Failure Report

### option_types

<details>
<summary>2 failed test(s)</summary>

#### ❌ option_tuple_some

| Field | Value |
|-------|-------|
| Rust | `error: Unknown function in option\_types: test\_option\_tuple` |
| JavaScript | `Pair: 42 and hello` |
| Error | Rust: error: Unknown function in option\_types: test\_option\_tuple vs JS: Pair: 42 and hello |

#### ❌ option_tuple_none

| Field | Value |
|-------|-------|
| Rust | `error: Unknown function in option\_types: test\_option\_tuple` |
| JavaScript | `No pair` |
| Error | Rust: error: Unknown function in option\_types: test\_option\_tuple vs JS: No pair |

</details>

### result_types

<details>
<summary>2 failed test(s)</summary>

#### ❌ result_question_mark_first_err

| Field | Value |
|-------|-------|
| Rust | `\{"error":"\"first failed\"","ok":false\}` |
| JavaScript | `\{"ok":false,"error":"first failed"\}` |
| Error | Rust: \{"error":"\"first failed\"","ok":false\} vs JS: \{"ok":false,"error":"first failed"\} |

#### ❌ result_question_mark_second_err

| Field | Value |
|-------|-------|
| Rust | `\{"error":"\"second failed\"","ok":false\}` |
| JavaScript | `\{"ok":false,"error":"second failed"\}` |
| Error | Rust: \{"error":"\"second failed\"","ok":false\} vs JS: \{"ok":false,"error":"second failed"\} |

</details>

### console_test

<details>
<summary>8 failed test(s)</summary>

#### ❌ basic_println

| Field | Value |
|-------|-------|
| Rust | `null` |
| JavaScript | `\{"stdout":\["","Hello, world\!","This is a simple message"\],"stderr":\[\]\}` |
| Error | Rust: null vs JS: \{"stdout":\["","Hello, world\!","This is a simple message"\],"stderr":\[\]\} |

#### ❌ println_with_variables

| Field | Value |
|-------|-------|
| Rust | `null` |
| JavaScript | `\{"stdout":\["Name: Alice","Age: 30","Score: 95\.5","User Alice is 30 years old with score 95\.5"\],"stderr":\[\]\}` |
| Error | Rust: null vs JS: \{"stdout":\["Name: Alice","Age: 30","Score: 95\.5","User Alice is 30 years old with score 95\.5"\],"stderr":\[\]\} |

#### ❌ println_with_expressions

| Field | Value |
|-------|-------|
| Rust | `null` |
| JavaScript | `\{"stdout":\["x \+ y = 30","x \* y = 200","Result: y is greater"\],"stderr":\[\]\}` |
| Error | Rust: null vs JS: \{"stdout":\["x \+ y = 30","x \* y = 200","Result: y is greater"\],"stderr":\[\]\} |

#### ❌ print_without_newline

| Field | Value |
|-------|-------|
| Rust | `null` |
| JavaScript | `\{"stdout":\["This is ","printed ","without newlines"\],"stderr":\[\]\}` |
| Error | Rust: null vs JS: \{"stdout":\["This is ","printed ","without newlines"\],"stderr":\[\]\} |

#### ❌ eprintln_error_output

| Field | Value |
|-------|-------|
| Rust | `null` |
| JavaScript | `\{"stdout":\[\],"stderr":\["This is an error message","Error code: 404","Failed to process: user\_data\.json"\]\}` |
| Error | Rust: null vs JS: \{"stdout":\[\],"stderr":\["This is an error message","Error code: 404","Failed to process: user\_data\.json"\]\} |

#### ❌ complex_formatting

| Field | Value |
|-------|-------|
| Rust | `null` |
| JavaScript | `\{"stdout":\["User Profile:","  ID: 12345","  Name: Bob","  Active: true","  Balance: $1250\.75"\],"stderr":\[\]\}` |
| Error | Rust: null vs JS: \{"stdout":\["User Profile:","  ID: 12345","  Name: Bob","  Active: true","  Balance: $1250\.75"\],"stderr":\[\]\} |

#### ❌ println_with_structs

| Field | Value |
|-------|-------|
| Rust | `null` |
| JavaScript | `\{"stdout":\["User: Charlie \(25\) \- charlie@example\.com"\],"stderr":\[\]\}` |
| Error | Rust: null vs JS: \{"stdout":\["User: Charlie \(25\) \- charlie@example\.com"\],"stderr":\[\]\} |

#### ❌ debug_output

| Field | Value |
|-------|-------|
| Rust | `null` |
| JavaScript | `\{"stdout":\["Point: 10,20","Maybe value: 42","Result: \[object Object\]"\],"stderr":\[\]\}` |
| Error | Rust: null vs JS: \{"stdout":\["Point: 10,20","Maybe value: 42","Result: \[object Object\]"\],"stderr":\[\]\} |

</details>

### advanced_features

<details>
<summary>8 failed test(s)</summary>

#### ❌ bigint_literals

| Field | Value |
|-------|-------|
| Rust | `9007199254740992` |
| JavaScript | `9007199254740993` |
| Error | Rust: 9007199254740992 vs JS: 9007199254740993 |

#### ❌ convert_km_to_miles

| Field | Value |
|-------|-------|
| Rust | `error: Unknown function in advanced\_features: convert\_km\_to\_miles` |
| JavaScript | `62\.137100000000004` |
| Error | Rust: error: Unknown function in advanced\_features: convert\_km\_to\_miles vs JS: 62\.137100000000004 |

#### ❌ distance_point_2d

| Field | Value |
|-------|-------|
| Rust | `error: Unknown function in advanced\_features: distance\_point2\_d` |
| JavaScript | `5` |
| Error | Rust: error: Unknown function in advanced\_features: distance\_point2\_d vs JS: 5 |

#### ❌ module_add

| Field | Value |
|-------|-------|
| Rust | `error: Unknown function in advanced\_features: add` |
| JavaScript | `30` |
| Error | Rust: error: Unknown function in advanced\_features: add vs JS: 30 |

#### ❌ module_multiply

| Field | Value |
|-------|-------|
| Rust | `error: Unknown function in advanced\_features: multiply` |
| JavaScript | `42` |
| Error | Rust: error: Unknown function in advanced\_features: multiply vs JS: 42 |

#### ❌ module_is_even_true

| Field | Value |
|-------|-------|
| Rust | `error: Unknown function in advanced\_features: is\_even` |
| JavaScript | `true` |
| Error | Rust: error: Unknown function in advanced\_features: is\_even vs JS: true |

#### ❌ module_is_even_false

| Field | Value |
|-------|-------|
| Rust | `error: Unknown function in advanced\_features: is\_even` |
| JavaScript | `false` |
| Error | Rust: error: Unknown function in advanced\_features: is\_even vs JS: false |

#### ❌ unsafe_function

| Field | Value |
|-------|-------|
| Rust | `error: Unknown function in advanced\_features: unsafe\_function` |
| JavaScript | `42` |
| Error | Rust: error: Unknown function in advanced\_features: unsafe\_function vs JS: 42 |

</details>

### closure_types_test

<details>
<summary>2 failed test(s)</summary>

#### ❌ closure_in_iterator

| Field | Value |
|-------|-------|
| Rust | `null` |
| JavaScript | `\{"stdout":\["2,4,6,8,10"\],"stderr":\[\]\}` |
| Error | Rust: null vs JS: \{"stdout":\["2,4,6,8,10"\],"stderr":\[\]\} |

#### ❌ filter_closure

| Field | Value |
|-------|-------|
| Rust | `null` |
| JavaScript | `\{"stdout":\["2,4"\],"stderr":\[\]\}` |
| Error | Rust: null vs JS: \{"stdout":\["2,4"\],"stderr":\[\]\} |

</details>

### parameter_destructuring

<details>
<summary>2 failed test(s)</summary>

#### ❌ tuple_params

| Field | Value |
|-------|-------|
| Rust | `error: Unknown function in parameter\_destructuring: test\_tuple\_params` |
| JavaScript | `8` |
| Error | Rust: error: Unknown function in parameter\_destructuring: test\_tuple\_params vs JS: 8 |

#### ❌ nested_tuple_params

| Field | Value |
|-------|-------|
| Rust | `error: Unknown function in parameter\_destructuring: test\_nested\_tuple\_params` |
| JavaScript | `10` |
| Error | Rust: error: Unknown function in parameter\_destructuring: test\_nested\_tuple\_params vs JS: 10 |

</details>

### test_macros

<details>
<summary>3 failed test(s)</summary>

#### ❌ test_panic_macros

| Field | Value |
|-------|-------|
| Rust | `error: Unreachable code should not be executed \(evaluating 'wasm\.runTestFunction\(ptr0, len0, ptr1, len1, ptr2, len2\)'\)` |
| JavaScript | `This is a panic message` |
| Error | Rust: error: Unreachable code should not be executed \(evaluating 'wasm\.runTestFunction\(ptr0, len0, ptr1, len1, ptr2, len2\)'\) vs JS: This is a panic message |

#### ❌ test_assert_macros_passing

| Field | Value |
|-------|-------|
| Rust | `null` |
| JavaScript | `undefined` |
| Error | Rust: null vs JS: undefined |

#### ❌ test_assert_macros_failing

| Field | Value |
|-------|-------|
| Rust | `error: Unreachable code should not be executed \(evaluating 'wasm\.runTestFunction\(ptr0, len0, ptr1, len1, ptr2, len2\)'\)` |
| JavaScript | `x should be less than y` |
| Error | Rust: error: Unreachable code should not be executed \(evaluating 'wasm\.runTestFunction\(ptr0, len0, ptr1, len1, ptr2, len2\)'\) vs JS: x should be less than y |

</details>

## Passing Modules

- ✅ **mathematical_operations**: 29 tests passed
- ✅ **match_expressions**: 18 tests passed
- ✅ **shadowing_test**: 6 tests passed (4 skipped)
- ✅ **simple_functions**: 10 tests passed

---

*Report generated by Rydshift Parity Test Runner*
