fn most_frequent_word(text: &str) -> (String, usize) {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut max_word = String::new();
    let mut max_count = 0;

    // Outer loop: for each unique word
    let mut i = 0;
    while i < words.len() {
        let mut count = 0;
        let word = words[i];

        // Only count if this word hasn't been counted before (check if first occurrence)
        let mut first = true;
        let mut j = 0;
        while j < i {
            if words[j] == word {
                first = false;
                break;
            }
            j += 1;
        }
        if !first {
            i += 1;
            continue;
        }

        // Count occurrences
        let mut k = 0;
        while k < words.len() {
            if words[k] == word {
                count += 1;
            }
            k += 1;
        }
        if count > max_count {
            max_count = count;
            max_word = word.to_string();
        }
        i += 1;
    }

    (max_word, max_count)
}

fn main() {
    let text = "the quick brown fox jumps over the lazy dog the quick brown fox";
    let (word, count) = most_frequent_word(text);
    println!("Most frequent word: \"{}\" ({} times)", word, count);
}
