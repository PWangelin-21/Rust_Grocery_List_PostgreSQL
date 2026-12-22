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
    // Loop presenting the user with options util quit is selected.
    loop {
        // Calls menu_options function.
        menu_options();
        // Asks the user to make their selection.
        println!("Enter your selection (1-5): ");
        // Take user input and store it.
        let selection = read_input();
        // Take user selection and match it.
        match selection.as_str() {
            "1" => println!("Viewing your grocery list"),
            "2" => println!("Add a grocery item"),
            "3" => println!("Remove a grocery item"),
            "4" => println!("Check off an item"),
            "5" => {
                println!("Happy Shopping!");
                println!("Goodbye!");
                break;
            }
            // Handles invalid input by the user.
            _ => println!("Invalid selection: Enter a valid selection (1-5)."),
        }
    }
}
