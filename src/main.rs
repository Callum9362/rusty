// main.rs - Entry point for the key-value store CLI

use kvstore::KvStore;

fn main() {
    println!("=== Rust Key-Value Store Demo ===\n");

    // Create a new store
    let mut store = KvStore::new();
    println!("Created new store");

    // Set some values
    println!("\n--- Setting values ---");
    store.set("name".to_string(), "Alice".to_string());
    println!("Set: name = Alice");

    store.set("age".to_string(), "30".to_string());
    println!("Set: age = 30");

    store.set("city".to_string(), "San Francisco".to_string());
    println!("Set: city = San Francisco");

    // Get values
    println!("\n--- Getting values ---");
    if let Some(value) = store.get("name") {
        println!("Get 'name': {}", value);
    }

    if let Some(value) = store.get("age") {
        println!("Get 'age': {}", value);
    }

    // Check existence
    println!("\n--- Checking existence ---");
    println!("Does 'name' exist? {}", store.exists("name"));
    println!("Does 'country' exist? {}", store.exists("country"));

    // Store stats
    println!("\n--- Store statistics ---");
    println!("Total keys: {}", store.len());
    println!("Is empty? {}", store.is_empty());

    // Update a value
    println!("\n--- Updating value ---");
    store.set("age".to_string(), "31".to_string());
    println!("Updated: age = 31");
    println!("Get 'age': {:?}", store.get("age"));

    // Delete a value
    println!("\n--- Deleting value ---");
    let deleted = store.delete("city");
    println!("Deleted 'city': {}", deleted);
    println!("Total keys: {}", store.len());

    // Try to delete non-existent key
    let deleted = store.delete("country");
    println!("Deleted 'country' (doesn't exist): {}", deleted);

    // Clear all
    println!("\n--- Clearing store ---");
    store.clear();
    println!("Store cleared");
    println!("Total keys: {}", store.len());
    println!("Is empty? {}", store.is_empty());

    println!("\n=== Demo complete! Run 'cargo test' to see tests ===");
}
