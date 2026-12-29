// Ready for review
// Input/output functionality
use std::io;

// Generate debug printing.
#[derive(Debug)]
// Holds the values of the grocery item
struct GroceryItem {
    // Number shown in the list; the user types it to pick this item.
    id: u32,
    // Name shown in the list; the user types it to name the item
    name: String,
    // Number shown in the list; the user types it to show quantity of the item.
    quantity: u32,
    // Checked is a true or false value specifying that the item has been crossed off the list.
    checked: bool,
}
// Methods for grocery item.
impl GroceryItem {
    // New item is built with the item starting out unchecked 3 parameters.
    fn new(id: u32, name: String, quantity: u32) -> GroceryItem {
        GroceryItem {
            id,
            name,
            quantity,
            // Begins as unchecked because the user hasn't specified the item has been bought.
            checked: false,
        }
    }
    // Method to check an item in the grocery list.
    fn check_off(&mut self) {
        // Changes checked to true.
        self.checked = true;
    }
}
// Holds grocery list and ids.
#[derive(Debug)]
struct GroceryList {
    items: Vec<GroceryItem>,
    next_id: u32,
}
// Methods for a GroceryList
impl GroceryList {
    // Build an empty list with the id starting at 1
    fn new() -> GroceryList {
        GroceryList {
            items: Vec::new(),
            next_id: 1,
        }
    }
    fn view(&self) {
        // Check to see if the list is empty by using a bool (.is_empty).
        if self.items.is_empty() {
            println!("There are no grocery items yet!");
        } else {
            // iter(): borrows each item and hands them back.
            for item in self.items.iter() {
                // Shows X if the item is checked off.
                let mark = if item.checked { "X" } else { " " };
                // Display grocery list.
                println!("{}. [{}] {} ({})", item.id, mark, item.name, item.quantity);
            }
        }
    }
    // Add a new item to the items list that is owned in main.
    fn add(&mut self) {
        // Prompt the user to enter the item.
        println!("Please enter the item you wish to add: ");
        // User entry of the item name.
        let name = read_input();
        // Prompt user for the quantity.
        println!("Enter the quantity needed: ");
        // Takes inputted quantity and checks to see if it's a proper number.
        let quantity: u32 = match read_input().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Invalid quantity, quantity must be a whole number!");
                return;
            }
        };
        // Check to ensure quantity isn't 0.
        if quantity == 0 {
            println!("Quantity must be at least 1 to be added!");
            println!("ITEM NOT ADDED!");
            return;
        }
        // Build a grocery item from it; takes user input for quantity, id is given to the product.
        let item = GroceryItem::new(self.next_id, name, quantity);
        // Visual confirmation for the user showing the item that was added
        println!("{} ({}) has been added!", item.name, item.quantity);
        // Take item and store it into the list
        self.items.push(item);
        // Move the counter forward so the next item gets a new id.
        self.next_id += 1;
    }
    // Check an item off the list using item id.
    fn check_off_item(&mut self) {
        // Check to see if the list is empty.
        if self.items.is_empty() {
            println!("There are no grocery items yet!");
            return;
        }
        // Shows the list to the user so the proper id can be found.
        self.view();
        println!("Enter the id of the item you wish to check off: ");
        // Take user input for ID check to make sure user entry is an approved number.
        let id: u32 = match read_input().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid ID!");
                return;
            }
        };
        // Search the list for an item with the entered id.
        for item in self.items.iter_mut() {
            if item.id == id {
                item.check_off();
                println!("{} is now checked off!", item.name);
                return;
            }
        }
        println!("No item with id {} found! ", id);
    }
    // Function to remove an item from grocery list.
    fn remove(&mut self) {
        if self.items.is_empty() {
            println!("There are no grocery items yet!");
            return;
        }
        // Show the list to the user so the proper id can be found.
        self.view();
        println!("Enter the id of the item you wish to delete: ");
        // Check for a valid user entered id.
        let id: u32 = match read_input().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid ID!");
                return;
            }
        };
        // Position of the matching item.
        let mut found: Option<usize> = None;
        // Search the positions to find the id.
        for (index, item) in self.items.iter().enumerate() {
            if item.id == id {
                // Remembers the position
                found = Some(index);
                // Once found loop closes
                break;
            }
        }
        // Remove after loop and once the list isn't borrowed anymore.
        match found {
            Some(index) => {
                let removed = self.items.remove(index);
                println!("{} has been removed from your list", removed.name);
            }
            None => println!("No item with id {} exists!", id),
        }
    }
}
// Generate debug printing.
#[derive(Debug)]
// The five actions a user can pick from the main menu.
enum MenuChoice {
    View,
    Add,
    Remove,
    CheckOff,
    Quit,
}
// Methods for MenuChoice.
impl MenuChoice {
    // Turns the user typed choice into a MenuChoice, or none if the input isn't 1-5.
    fn from_input(input: &str) -> Option<MenuChoice> {
        match input {
            "1" => Some(MenuChoice::View),
            "2" => Some(MenuChoice::Add),
            "3" => Some(MenuChoice::Remove),
            "4" => Some(MenuChoice::CheckOff),
            "5" => Some(MenuChoice::Quit),
            _ => None,
        }
    }
}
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
    let mut list = GroceryList::new();
    // Loop presenting the user with options util quit is selected.
    loop {
        // Calls menu_options function.
        menu_options();
        // Asks the user to make their selection.
        println!("Enter your selection (1-5): ");
        // Take user input and store it.
        let selection = read_input();
        // Take user selection and match it.
        match MenuChoice::from_input(&selection) {
            Some(MenuChoice::View) => {
                println!("Viewing your grocery list");
                list.view();
            }
            Some(MenuChoice::Add) => {
                println!("Add a grocery item");
                list.add();
            }
            Some(MenuChoice::Remove) => {
                println!("Remove a grocery item");
                list.remove();
            }
            Some(MenuChoice::CheckOff) => {
                println!("Check off an item");
                list.check_off_item();
            }
            Some(MenuChoice::Quit) => {
                println!("Happy Shopping!");
                println!("Goodbye!");
                break;
            }
            // Handles invalid input by the user.
            None => println!("Invalid selection: Enter a valid selection (1-5)."),
        }
    }
}
