// Declare a constant for the freezing point of water
const FREEZING_POINT_F: f64 = 32.0;

// Function to convert Fahrenheit to Celsius
fn fahrenheit_to_celsius(f: f64) -> f64 {
    (f - FREEZING_POINT_F) * 5.0 / 9.0
}

// Function to convert Celsius to Fahrenheit
fn celsius_to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + FREEZING_POINT_F
}

fn main() {
    // 1. Declare a mutable variable with a temperature in Fahrenheit
    let mut temp_f: f64 = 32.0;

    // 2. Convert to Celsius using your function and print the result
    let temp_c: f64 = fahrenheit_to_celsius(temp_f);
    println!("Temperature in Fahrenheit: {}", temp_f);
    println!("Converted to Celsius: {}", temp_c);

    // 3. Use a loop to convert and print the next 5 integer temperatures
    let mut i = 1;
    while i <= 5 {
        temp_f = temp_f + 1.0;
        let temp_c = fahrenheit_to_celsius(temp_f);

        println!("Temperature in Fahrenheit: {}", temp_f);
        println!("Converted to Celsius: {}", temp_c);

        i = i + 1;
    }
}
