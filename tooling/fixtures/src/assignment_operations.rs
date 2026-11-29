// Test case for assignment operators and complex expressions
// This file tests the improved expression compilation including:
// - Assignment operators (+=, -=, *=, /=, %=)
// - Complex mathematical expressions
// - Type casting
// - Various expression combinations

pub fn test_assignment_operators(mut counter_value: i32, increment_amount: i32) -> i32 {
    let mut total_score = 0;
    let mut bonus_points = 10;
    let mut _multiplier_rate = 1.5;
    let mut remaining_lives = 3;

    // Basic assignment operators
    total_score += increment_amount;
    bonus_points -= 2;
    counter_value *= 3;
    remaining_lives /= 2;
    total_score %= 100;

    // Complex expressions with assignment
    total_score += (bonus_points * 2) + increment_amount;
    _multiplier_rate *= (counter_value as f64) / 10.0;
    let _unused_bonus = bonus_points - (remaining_lives + 1) * 2;

    total_score
}

pub fn calculate_complex_math(base_value: f64, power_factor: f64, adjustment_rate: f64) -> f64 {
    let calculation_step = power_factor * 2.0;

    // Complex mathematical expressions
    let mut result_value = (base_value + calculation_step) * adjustment_rate;
    result_value += (power_factor.sqrt() * base_value) / 3.0;
    result_value -= (adjustment_rate.powi(2) + calculation_step) / 2.0;

    // Type casting with complex expressions
    let integer_part = result_value as i32;
    let fractional_part = result_value - (integer_part as f64);

    // More complex calculations
    let final_adjustment = (integer_part as f64 * 0.1) + (fractional_part * 2.0);
    result_value += final_adjustment;

    result_value
}

pub struct CalculationState {
    pub current_value: f64,
    pub operation_count: i32,
    pub is_active: bool,
    pub last_result: Option<f64>,
}

impl CalculationState {
    pub fn new_instance(initial_value: f64) -> Self {
        CalculationState {
            current_value: initial_value,
            operation_count: 0,
            is_active: true,
            last_result: None,
        }
    }

    pub fn perform_calculation(&mut self, input_value: f64, operation_type: i32) -> f64 {
        self.operation_count += 1;
        let previous_value = self.current_value;

        match operation_type {
            1 => {
                self.current_value += input_value;
                self.current_value *= 1.1; // Apply bonus
            }
            2 => {
                self.current_value -= input_value;
                self.current_value /= 1.05; // Apply penalty
            }
            3 => {
                self.current_value *= input_value;
                let bonus_factor = (self.operation_count as f64) / 10.0;
                self.current_value += bonus_factor;
            }
            4 => {
                if input_value != 0.0 {
                    self.current_value /= input_value;
                    self.current_value -= 0.1; // Small adjustment
                }
            }
            _ => {
                // Complex calculation for unknown operation
                let temp_result = (previous_value + input_value) / 2.0;
                self.current_value = temp_result * 0.9 + (self.operation_count as f64 * 0.01);
            }
        }

        self.last_result = Some(previous_value);
        self.current_value
    }

    pub fn apply_percentage_change(&mut self, percentage_value: f64) {
        let change_amount = self.current_value * (percentage_value / 100.0);
        self.current_value += change_amount;

        // Complex conditional expression
        if self.current_value > 1000.0 {
            self.current_value *= 0.95; // Apply cap reduction
        } else if self.current_value < 10.0 {
            self.current_value += 5.0; // Minimum boost
        }
    }

    pub fn get_weighted_average(&self, other_values: Vec<f64>, weight_factors: Vec<f64>) -> f64 {
        let mut total_weighted = 0.0;
        let mut total_weights = 0.0;

        for (i, value) in other_values.iter().enumerate() {
            if i < weight_factors.len() {
                let weight = weight_factors[i];
                total_weighted += value * weight;
                total_weights += weight;
            }
        }

        // Include current value with higher weight
        total_weighted += self.current_value * 2.0;
        total_weights += 2.0;

        if total_weights > 0.0 {
            total_weighted / total_weights
        } else {
            self.current_value
        }
    }
}

pub fn process_array_operations(input_numbers: Vec<i32>, scale_factor: f64) -> Vec<f64> {
    let mut result_list = Vec::new();
    let mut running_total = 0.0;

    for current_number in input_numbers {
        let scaled_value = (current_number as f64) * scale_factor;
        running_total += scaled_value;

        // Complex expression with multiple operations
        let processed_value = (scaled_value + running_total) / 2.0;
        let final_value = processed_value * 1.1 + (current_number as f64 * 0.01);

        result_list.push(final_value);
    }

    result_list
}

pub fn demonstrate_type_casting(
    integer_value: i32,
    float_value: f64,
    string_value: String,
) -> String {
    // Various type casting scenarios
    let int_to_float = integer_value as f64;
    let float_to_int = float_value as i32;
    let calculation_result = (int_to_float + float_value) * 2.0;

    // Complex expression with casting
    let mixed_calculation = ((integer_value + float_to_int) as f64) / 3.0;
    let percentage_value = (mixed_calculation / calculation_result) * 100.0;

    format!(
        "Original: {}, Calculated: {:.2}, Percentage: {:.1}%, String: {}",
        integer_value, calculation_result, percentage_value, string_value
    )
}

pub fn main() {
    let mut calc_state = CalculationState::new_instance(100.0);

    // Test assignment operations
    let result1 = test_assignment_operators(5, 10);
    println!("Assignment test result: {}", result1);

    // Test complex math
    let result2 = calculate_complex_math(50.0, 3.0, 1.2);
    println!("Complex math result: {:.2}", result2);

    // Test calculation state
    let calc_result = calc_state.perform_calculation(25.0, 1);
    calc_state.apply_percentage_change(15.0);
    println!("Calculation state result: {:.2}", calc_result);

    // Test array operations
    let numbers = vec![1, 2, 3, 4, 5];
    let processed = process_array_operations(numbers, 2.5);
    println!("Processed array: {:?}", processed);

    // Test type casting
    let cast_result = demonstrate_type_casting(42, 3.4, "test".to_string());
    println!("Type casting result: {}", cast_result);

    println!(
        "test_assignment_operators(0, 0) = {:?}",
        test_assignment_operators(0, 0)
    );
    println!(
        "calculate_complex_math(0.0, 0.0, 0.0) = {:?}",
        calculate_complex_math(0.0, 0.0, 0.0)
    );
    for operation_type in [2, 3, 4, 99] {
        println!(
            "calc_state.perform_calculation(operation) = {:?}",
            calc_state.perform_calculation(2.0, operation_type)
        );
    }
    println!(
        "calc_state.get_weighted_average(...) = {:?}",
        calc_state.get_weighted_average(vec![10.0, 20.0], vec![1.0, 3.0])
    );
    println!(
        "calc_state.get_weighted_average(empty) = {:?}",
        calc_state.get_weighted_average(Vec::new(), Vec::new())
    );
    println!(
        "process_array_operations(empty) = {:?}",
        process_array_operations(Vec::new(), 2.5)
    );
    println!(
        "demonstrate_type_casting(...) = {:?}",
        demonstrate_type_casting(-4, 2.5, String::new())
    );
}
