// Input/output functionality
use std::io;

fn menu_options() {
        // Present grocery list options to the user.
        println!("------ Grocery List Options ------");
        println!("1. View your grocery list");
        println!("2. Add a grocery item");
        println!("3. Remove a grocery item");
        println!("4. Check off an item");
        println!("5. Quit");
}

fn read_input() -> String {
        // User enters their selection
        let mut selection = String::new();
        // input/output
        // Handles user input.
        io::stdin()
            .read_line(&mut selection)
            .expect("Failed to read selection");
        selection.trim().to_string()
}
fn main() {
        // Calls menu_options function
        menu_options();
        // Asks the user to make their selection.
        println!("Enter your selection (1-5): ");
        // takes the user input and stores it
        let selection = read_input();
}