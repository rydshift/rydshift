# Rydshift Parity Test Results

Generated: 2025-12-05T23:31:28.990Z

## Summary

| Metric | Value |
|--------|-------|
| Mode | JavaScript Only |
| Total Tests | 136 |
| Passed | 95 ✅ |
| Failed | 41 ❌ |
| Skipped | 11 ⏭️ |
| Pass Rate | 69.9% |

## Module Results

| Module | Total | Passed | Failed | Skipped | Status |
|--------|-------|--------|--------|---------|--------|
| mathematical_operations | 29 | 29 | 0 | 0 | ✅ Pass |
| option_types | 15 | 10 | 5 | 0 | ⚠️ Partial |
| result_types | 14 | 14 | 0 | 7 | ✅ Pass |
| match_expressions | 18 | 16 | 2 | 0 | ⚠️ Partial |
| shadowing_test | 10 | 10 | 0 | 4 | ✅ Pass |
| console_test | 8 | 0 | 8 | 0 | ❌ Fail |
| advanced_features | 20 | 0 | 20 | 0 | ❌ Fail |
| closure_types_test | 3 | 0 | 3 | 0 | ❌ Fail |
| parameter_destructuring | 5 | 5 | 0 | 0 | ✅ Pass |
| simple_functions | 10 | 9 | 1 | 0 | ⚠️ Partial |
| test_macros | 4 | 2 | 2 | 0 | ⚠️ Partial |

## Detailed Failure Report

### option_types

<details>
<summary>5 failed test(s)</summary>

#### ❌ basic_if_let_some_value

| Field | Value |
|-------|-------|
| Rust | `Got number: 42` |
| JavaScript | `undefined` |
| Error | Expected: Got number: 42
Actual:   undefined |

#### ❌ match_option_simple_some

| Field | Value |
|-------|-------|
| Rust | `Text: hello` |
| JavaScript | `undefined` |
| Error | Expected: Text: hello
Actual:   undefined |

#### ❌ option_tuple_some

| Field | Value |
|-------|-------|
| Rust | `Pair: 42 and hello` |
| JavaScript | `undefined` |
| Error | Expected: Pair: 42 and hello
Actual:   undefined |

#### ❌ if_let_chain_both

| Field | Value |
|-------|-------|
| Rust | `Both: 10 and world` |
| JavaScript | `undefined` |
| Error | Expected: Both: 10 and world
Actual:   undefined |

#### ❌ if_let_chain_first_only

| Field | Value |
|-------|-------|
| Rust | `Only number: 10` |
| JavaScript | `undefined` |
| Error | Expected: Only number: 10
Actual:   undefined |

</details>

### match_expressions

<details>
<summary>2 failed test(s)</summary>

#### ❌ enum_match_rgb

| Field | Value |
|-------|-------|
| Rust | `rgb\(255, 128, 64\)` |
| JavaScript | `undefined` |
| Error | Expected: rgb\(255, 128, 64\)
Actual:   undefined |

#### ❌ enum_match_named

| Field | Value |
|-------|-------|
| Rust | `named: crimson` |
| JavaScript | `undefined` |
| Error | Expected: named: crimson
Actual:   undefined |

</details>

### console_test

<details>
<summary>8 failed test(s)</summary>

#### ❌ basic_println

| Field | Value |
|-------|-------|
| Rust | `\{"stdout":\["","Hello, world\!","This is a simple message"\],"stderr":\[\]\}` |
| JavaScript | `\{"stdout":\[\],"stderr":\[\]\}` |
| Error | Console output mismatch |

#### ❌ println_with_variables

| Field | Value |
|-------|-------|
| Rust | `\{"stdout":\["Name: Alice","Age: 30","Score: 95\.5","User Alice is 30 years old with score 95\.5"\],"stderr":\[\]\}` |
| JavaScript | `\{"stdout":\[\],"stderr":\[\]\}` |
| Error | Console output mismatch |

#### ❌ println_with_expressions

| Field | Value |
|-------|-------|
| Rust | `\{"stdout":\["x \+ y = 30","x \* y = 200","Result: y is greater"\],"stderr":\[\]\}` |
| JavaScript | `\{"stdout":\[\],"stderr":\[\]\}` |
| Error | Console output mismatch |

#### ❌ print_without_newline

| Field | Value |
|-------|-------|
| Rust | `\{"stdout":\["This is ","printed ","without newlines"\],"stderr":\[\]\}` |
| JavaScript | `\{"stdout":\[\],"stderr":\[\]\}` |
| Error | Console output mismatch |

#### ❌ eprintln_error_output

| Field | Value |
|-------|-------|
| Rust | `\{"stdout":\[\],"stderr":\["This is an error message","Error code: 404","Failed to process: user\_data\.json"\]\}` |
| JavaScript | `\{"stdout":\[\],"stderr":\[\]\}` |
| Error | Console output mismatch |

#### ❌ complex_formatting

| Field | Value |
|-------|-------|
| Rust | `\{"stdout":\["User Profile:","  ID: 12345","  Name: Bob","  Active: true","  Balance: $1250\.75"\],"stderr":\[\]\}` |
| JavaScript | `\{"stdout":\[\],"stderr":\[\]\}` |
| Error | Console output mismatch |

#### ❌ println_with_structs

| Field | Value |
|-------|-------|
| Rust | `\{"stdout":\["User: Charlie \(25\) \- charlie@example\.com"\],"stderr":\[\]\}` |
| JavaScript | `\{"stdout":\[\],"stderr":\[\]\}` |
| Error | Console output mismatch |

#### ❌ debug_output

| Field | Value |
|-------|-------|
| Rust | `\{"stdout":\["Point: 10,20","Maybe value: 42","Result: \[object Object\]"\],"stderr":\[\]\}` |
| JavaScript | `\{"stdout":\[\],"stderr":\[\]\}` |
| Error | Console output mismatch |

</details>

### advanced_features

<details>
<summary>20 failed test(s)</summary>

#### ❌ bigint_literals

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js"` |
| Error | Failed to load JS module: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js" |

#### ❌ bigint_arithmetic

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js"` |
| Error | Failed to load JS module: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js" |

#### ❌ get_static_number

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js"` |
| Error | Failed to load JS module: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js" |

#### ❌ point_methods

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js"` |
| Error | Failed to load JS module: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js" |

#### ❌ traffic_light_duration

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js"` |
| Error | Failed to load JS module: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js" |

#### ❌ drawable_rectangle

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js"` |
| Error | Failed to load JS module: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js" |

#### ❌ drawable_circle

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js"` |
| Error | Failed to load JS module: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js" |

#### ❌ process_message_quit

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js"` |
| Error | Failed to load JS module: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js" |

#### ❌ process_message_move

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js"` |
| Error | Failed to load JS module: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js" |

#### ❌ process_message_write

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js"` |
| Error | Failed to load JS module: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js" |

#### ❌ process_message_color

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js"` |
| Error | Failed to load JS module: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js" |

#### ❌ create_move_message

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js"` |
| Error | Failed to load JS module: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js" |

#### ❌ create_color_message

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js"` |
| Error | Failed to load JS module: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js" |

#### ❌ convert_km_to_miles

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js"` |
| Error | Failed to load JS module: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js" |

#### ❌ distance_point_2d

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js"` |
| Error | Failed to load JS module: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js" |

#### ❌ module_add

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js"` |
| Error | Failed to load JS module: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js" |

#### ❌ module_multiply

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js"` |
| Error | Failed to load JS module: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js" |

#### ❌ module_is_even_true

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js"` |
| Error | Failed to load JS module: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js" |

#### ❌ module_is_even_false

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js"` |
| Error | Failed to load JS module: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js" |

#### ❌ unsafe_function

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js"` |
| Error | Failed to load JS module: 2 errors building "/Users/jakoblochinski/Softworks/GitHub/rydshift/rydshift/outputs/javascript/advanced\_features/output\.js" |

</details>

### closure_types_test

<details>
<summary>3 failed test(s)</summary>

#### ❌ closure_with_explicit_types

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: BuildMessage: Unexpected \.\.\.` |
| Error | Failed to load JS module: BuildMessage: Unexpected \.\.\. |

#### ❌ closure_in_iterator

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: BuildMessage: Unexpected \.\.\.` |
| Error | Failed to load JS module: BuildMessage: Unexpected \.\.\. |

#### ❌ filter_closure

| Field | Value |
|-------|-------|
| Rust | `N/A` |
| JavaScript | `error: BuildMessage: Unexpected \.\.\.` |
| Error | Failed to load JS module: BuildMessage: Unexpected \.\.\. |

</details>

### simple_functions

<details>
<summary>1 failed test(s)</summary>

#### ❌ get_user_display_name

| Field | Value |
|-------|-------|
| Rust | `John Doe` |
| JavaScript | `undefined` |
| Error | Expected: John Doe
Actual:   undefined |

</details>

### test_macros

<details>
<summary>2 failed test(s)</summary>

#### ❌ test_panic_macros

| Field | Value |
|-------|-------|
| Rust | `panic` |
| JavaScript | `undefined` |
| Error | Expected panic but function succeeded |

#### ❌ test_assert_macros_failing

| Field | Value |
|-------|-------|
| Rust | `panic` |
| JavaScript | `undefined` |
| Error | Expected panic but function succeeded |

</details>

## Passing Modules

- ✅ **mathematical_operations**: 29 tests passed
- ✅ **result_types**: 7 tests passed (7 skipped)
- ✅ **shadowing_test**: 6 tests passed (4 skipped)
- ✅ **parameter_destructuring**: 5 tests passed

---

*Report generated by Rydshift Parity Test Runner*
