// integration_tests.rs - Integration tests for the key-value store

use kvstore::KvStore;

#[test]
fn test_store_creation() {
    let store = KvStore::new();
    assert!(store.is_empty());
}

#[test]
fn test_basic_workflow() {
    let mut store = KvStore::new();

    // Store should start empty
    assert!(store.is_empty());

    // Add a key
    store.set("user:1".to_string(), "John Doe".to_string());
    assert!(!store.is_empty());

    // Retrieve it
    let value = store.get("user:1");
    assert_eq!(value, Some("John Doe".to_string()));

    // Delete it
    assert!(store.delete("user:1"));
    assert!(store.is_empty());
}

#[test]
fn test_multiple_stores_are_independent() {
    let mut store1 = KvStore::new();
    let mut store2 = KvStore::new();

    store1.set("key".to_string(), "value1".to_string());
    store2.set("key".to_string(), "value2".to_string());

    assert_eq!(store1.get("key"), Some("value1".to_string()));
    assert_eq!(store2.get("key"), Some("value2".to_string()));
}

#[test]
fn test_large_dataset() {
    let mut store = KvStore::new();

    // Insert 1000 key-value pairs
    for i in 0..1000 {
        store.set(format!("key{}", i), format!("value{}", i));
    }

    assert_eq!(store.len(), 1000);

    // Verify some random values
    assert_eq!(store.get("key0"), Some("value0".to_string()));
    assert_eq!(store.get("key500"), Some("value500".to_string()));
    assert_eq!(store.get("key999"), Some("value999".to_string()));

    // Delete half of them
    for i in 0..500 {
        assert!(store.delete(&format!("key{}", i)));
    }

    assert_eq!(store.len(), 500);
}

#[test]
fn test_special_characters_in_keys() {
    let mut store = KvStore::new();

    let special_keys = vec![
        "key with spaces",
        "key:with:colons",
        "key/with/slashes",
        "key-with-dashes",
        "key_with_underscores",
        "key.with.dots",
        "key@with@symbols",
    ];

    for key in &special_keys {
        store.set(key.to_string(), format!("value for {}", key));
    }

    for key in &special_keys {
        assert!(store.exists(key));
        assert_eq!(store.get(key), Some(format!("value for {}", key)));
    }
}

#[test]
fn test_unicode_support() {
    let mut store = KvStore::new();

    store.set("emoji".to_string(), "🦀🚀✨".to_string());
    store.set("中文".to_string(), "你好世界".to_string());
    store.set("español".to_string(), "¡Hola Mundo!".to_string());
    store.set("العربية".to_string(), "مرحبا بالعالم".to_string());

    assert_eq!(store.get("emoji"), Some("🦀🚀✨".to_string()));
    assert_eq!(store.get("中文"), Some("你好世界".to_string()));
    assert_eq!(store.get("español"), Some("¡Hola Mundo!".to_string()));
    assert_eq!(store.get("العربية"), Some("مرحبا بالعالم".to_string()));
}

#[test]
fn test_long_values() {
    let mut store = KvStore::new();

    let long_value = "a".repeat(10000);
    store.set("long".to_string(), long_value.clone());

    assert_eq!(store.get("long"), Some(long_value));
}

#[test]
fn test_overwrite_behavior() {
    let mut store = KvStore::new();

    // Set initial value
    store.set("counter".to_string(), "1".to_string());
    assert_eq!(store.len(), 1);

    // Overwrite multiple times
    for i in 2..=10 {
        store.set("counter".to_string(), i.to_string());
        assert_eq!(store.len(), 1); // Length should stay 1
    }

    assert_eq!(store.get("counter"), Some("10".to_string()));
}

#[test]
fn test_clear_and_repopulate() {
    let mut store = KvStore::new();

    // Populate
    for i in 0..100 {
        store.set(format!("key{}", i), format!("value{}", i));
    }
    assert_eq!(store.len(), 100);

    // Clear
    store.clear();
    assert_eq!(store.len(), 0);
    assert!(store.is_empty());

    // Repopulate with different data
    for i in 0..50 {
        store.set(format!("newkey{}", i), format!("newvalue{}", i));
    }
    assert_eq!(store.len(), 50);

    // Old keys should not exist
    assert_eq!(store.get("key0"), None);
    // New keys should exist
    assert_eq!(store.get("newkey0"), Some("newvalue0".to_string()));
}
