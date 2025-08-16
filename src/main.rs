use std::io::{self, Write};

// Clear the terminal screen on Windows
#[cfg(windows)]
fn clear_screen() {
    std::process::Command::new("cmd")
        .args(&["/C", "cls"])
        .status()
        .unwrap();
}

// Clear the terminal screen on Unix/Linux/Mac
#[cfg(not(windows))]
fn clear_screen() {
    print!("\x1B[2J\x1B[1;1H");
    std::io::stdout().flush().unwrap();
}

fn main() {
    // Used to display the welcome screen only once
    let mut is_first_run = true;

    // Array of emoji categories and their Unicode ranges
    let emoji_ranges = [
        ("Smileys & Emotion", 0x1F600..=0x1F64F),
        ("Symbols & Pictographs", 0x1F300..=0x1F5FF),
        ("Transport & Map", 0x1F680..=0x1F6FF),
        ("Alchemical Symbols", 0x1F700..=0x1F77F),
        ("Geometric Shapes Extended", 0x1F780..=0x1F7FF),
        ("Supplemental Arrows-C", 0x1F800..=0x1F8FF),
        ("Supplemental Symbols and Pictographs", 0x1F900..=0x1F9FF),
        ("Chess Symbols, etc.", 0x1FA00..=0x1FA6F),
        ("Symbols and Pictographs Extended-A", 0x1FA70..=0x1FAFF),
        ("Miscellaneous Symbols", 0x2600..=0x26FF),
        ("Dingbats", 0x2700..=0x27BF),
    ];

    // Main menu loop
    loop {    
        // Show the welcome screen only on the first run
        if is_first_run {
            clear_screen();
            println!("*** E M O J I S   V I E W E R ***");
            is_first_run = false;
        }

        // Display the list of categories
        println!("");
        for (i, (name, _)) in emoji_ranges.iter().enumerate() {
            println!("{}. {}", i + 1, name);
        }
        println!("12. Quit");
        print!("\nPlease select a category: ");
        io::stdout().flush().unwrap(); // Flush to ensure prompt is shown before input

        // Read user input
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();
        // Try to parse the input as a number
        let choice: usize = match input.parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Enter a valid number");
                continue;
            }
        };

        // If user chooses 12, exit the program
        if choice == 12 {
            println!("Bye!");
            break;
        } else if choice >= 1 && choice <= 11 {
            // Display the selected category
            clear_screen();            
            let (name, range) = &emoji_ranges[choice - 1];
            println!("Category: {}\n", name);
            let mut count = 0;
            // Iterate over the Unicode range for the category
            for code in range.clone() {
                // Convert code point to char if valid
                if let Some(emoji) = std::char::from_u32(code) {
                    // Only print non-control, non-ASCII characters
                    if !emoji.is_control() && !emoji.is_ascii() {
                        print!("{} U+{:X}\t", emoji, code);
                        count += 1;
                        // Print 8 emojis per line
                        if count % 8 == 0 {
                            println!();
                        }
                    }
                }
            }
            // Print a newline if the last line is not complete
            if count % 8 != 0 {
                println!();
            }
        } else {
            // Error message for invalid menu choice
            println!("Enter a number between 1 and 12");
        }
    }
}
