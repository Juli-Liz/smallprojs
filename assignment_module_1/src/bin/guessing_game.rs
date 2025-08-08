// Function to check the guess
fn check_guess(guess: i32, secret: i32) -> i32 {
    if guess == secret {
        0
    } else if guess > secret {
        1
    } else {
        -1
    }
}

fn main() {
    // 1. Hard-code the secret number (can be any number you like)
    let secret: i32 = 12;

    // Simulate user guesses with an array (since we can't use real input)
    let guesses: [i32; 6] = [7, 16, 11, 13, 12, 15];

    let mut attempts = 0;
    let mut i = 0;

    loop {
        if i >= guesses.len() {
            // Ran out of guesses, end the game
            println!("Out of guesses! The secret was {}", secret);
            break;
        }

        let guess = guesses[i];
        attempts = attempts + 1;

        let result = check_guess(guess, secret);

        if result == 0 {
            println!("Guess {}: {} is correct! You win!", attempts, guess);
            break;
        } else if result == 1 {
            println!("Guess {}: {} is too high.", attempts, guess);
        } else {
            println!("Guess {}: {} is too low.", attempts, guess);
        }

        i = i + 1;
    }

    println!("It took {} guesses.", attempts);
}
