# Emojis Viewer

This is a simple interactive Rust terminal program to explore Unicode emoji characters by category and learn Rust.

## Purpose

- Display a menu of 11 main emoji categories (Smileys, Symbols, Transport, etc.).
- Let the user select a category and view all emojis in that Unicode range, with their code points.
- Show 8 emojis per line for easy reading.
- Works on Linux, macOS, and Windows (screen clearing is handled for each OS).
- Option 12 allows the user to quit the program.

## Usage

1. Build and run the program with Cargo:

```bash
cargo run
```

2. Select a category by entering its number (1-11) and press Enter.
3. View the emojis for that category. Enter another number to view a different category, or 12 to quit.

## Requirements

- Rust toolchain (https://rustup.rs)
- Unicode-supporting terminal (most modern terminals)

## Example

```
*** E M O J I S   V I E W E R ***
1. Smileys & Emotion
2. Symbols & Pictographs
...
12. Quit

Please select a category: 1
Category: Smileys & Emotion
😀 U+1F600    😁 U+1F601    😂 U+1F602    ...
```

## License

MIT License
