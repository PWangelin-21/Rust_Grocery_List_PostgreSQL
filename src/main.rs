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

// Add a new item to the items list that is owned in main.
fn add_item(items: &mut Vec<String>) {
    // Prompt the user to enter the item.
    println!("Please enter the item you wish to add: ");
    // User entry goes here and is read.
    let item = read_input();
    // Visual confirmation for the user showing the item that was added
    println!("{} has been added!", item);
    // Take item and store it into the list
    items.push(item);
}

fn view_items(items: &Vec<String>) {
    // Check to see if the list is empty by using a bool (.is_empty).
    if items.is_empty() {
        println!("There are no grocery items yet!");
    } else {
        // iter(): borrows each item and hands them back.
        // enumerate(): gives each item a position.
        // (position, item)
        for (i, item) in items.iter().enumerate() {
            // Display numbered grocery list.
            // i + 1 starts the list numbered at 1
            println!("Grocery item {}: {}", i + 1, item);
        }
    }
}
fn main() {
    // Creates an empty mutable list where each item is an owned string,
    let mut items: Vec<String> = Vec::new();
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
            "1" => {
                println!("Viewing your grocery list");
                view_items(&items);
            },
            "2" => {
                println!("Add a grocery item");
                add_item(&mut items);
            },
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
