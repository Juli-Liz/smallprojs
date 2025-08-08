// 1. Array of 10 integer numbers
fn is_even(n: i32) -> bool {
    n % 2 == 0
}

fn main() {
    // Numbers chosen 
    let numbers: [i32; 10] = [5, 6, 9, 10, 12, 15, 17, 18, 20, 30];

    for i in 0..numbers.len() {
        let n = numbers[i];
        
        // Print if it's even or odd for all numbers
        if is_even(n) {
            println!("{} is Even", n);
        } else {
            println!("{} is Odd", n);
        }

        // Fizz/Buzz/FizzBuzz logic
        if n % 3 == 0 && n % 5 == 0 {
            println!("{}: FizzBuzz", n);
        } else if n % 3 == 0 {
            println!("{}: Fizz", n);
        } else if n % 5 == 0 {
            println!("{}: Buzz", n);
        }
    }

    // While loop to sum all numbers
    let mut sum = 0;
    let mut idx = 0;
    while idx < numbers.len() {
        sum += numbers[idx];
        idx += 1;
    }
    println!("Sum of all numbers: {}", sum);

    // Loop to find largest number
    let mut largest = numbers[0];
    let mut i = 1;
    loop {
        if i >= numbers.len() {
            break;
        }
        if numbers[i] > largest {
            largest = numbers[i];
        }
        i += 1;
    }
    println!("Largest number: {}", largest);
}
