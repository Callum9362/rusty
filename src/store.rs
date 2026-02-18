// store.rs - Core key-value store implementation
use std::collections::HashMap;

/// A simple in-memory key-value store
#[derive(Debug, Default)]
pub struct KvStore {
    map: HashMap<String, String>,
}

impl KvStore {
    /// Creates a new empty KvStore
    pub fn new() -> Self {
        KvStore {
            map: HashMap::new(),
        }
    }

    /// Sets a key-value pair in the store
    /// If the key already exists, the value is updated
    pub fn set(&mut self, key: String, value: String) {
        self.map.insert(key, value);
    }

    /// Gets a value by key
    /// Returns Some(String) if the key exists, None otherwise
    pub fn get(&self, key: &str) -> Option<String> {
        self.map.get(key).cloned()
    }

    /// Deletes a key-value pair from the store
    /// Returns true if the key existed, false otherwise
    pub fn delete(&mut self, key: &str) -> bool {
        self.map.remove(key).is_some()
    }

    /// Checks if a key exists in the store
    pub fn exists(&self, key: &str) -> bool {
        self.map.contains_key(key)
    }

    /// Clears all key-value pairs from the store
    pub fn clear(&mut self) {
        self.map.clear();
    }

    /// Returns the number of key-value pairs in the store
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Returns true if the store is empty
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_store_is_empty() {
        let store = KvStore::new();
        assert_eq!(store.len(), 0);
        assert!(store.is_empty());
    }

    #[test]
    fn test_set_and_get() {
        let mut store = KvStore::new();
        store.set("key1".to_string(), "value1".to_string());

        assert_eq!(store.get("key1"), Some("value1".to_string()));
        assert_eq!(store.len(), 1);
    }

    #[test]
    fn test_get_nonexistent_key() {
        let store = KvStore::new();
        assert_eq!(store.get("nonexistent"), None);
    }

    #[test]
    fn test_set_updates_existing_key() {
        let mut store = KvStore::new();
        store.set("key1".to_string(), "value1".to_string());
        store.set("key1".to_string(), "value2".to_string());

        assert_eq!(store.get("key1"), Some("value2".to_string()));
        assert_eq!(store.len(), 1); // Should still be 1, not 2
    }

    #[test]
    fn test_delete_existing_key() {
        let mut store = KvStore::new();
        store.set("key1".to_string(), "value1".to_string());

        let deleted = store.delete("key1");
        assert!(deleted);
        assert_eq!(store.get("key1"), None);
        assert_eq!(store.len(), 0);
    }

    #[test]
    fn test_delete_nonexistent_key() {
        let mut store = KvStore::new();
        let deleted = store.delete("nonexistent");
        assert!(!deleted);
    }

    #[test]
    fn test_exists() {
        let mut store = KvStore::new();
        store.set("key1".to_string(), "value1".to_string());

        assert!(store.exists("key1"));
        assert!(!store.exists("key2"));
    }

    #[test]
    fn test_clear() {
        let mut store = KvStore::new();
        store.set("key1".to_string(), "value1".to_string());
        store.set("key2".to_string(), "value2".to_string());
        store.set("key3".to_string(), "value3".to_string());

        assert_eq!(store.len(), 3);

        store.clear();

        assert_eq!(store.len(), 0);
        assert!(store.is_empty());
        assert_eq!(store.get("key1"), None);
    }

    #[test]
    fn test_multiple_operations() {
        let mut store = KvStore::new();

        // Add some keys
        store.set("name".to_string(), "Alice".to_string());
        store.set("age".to_string(), "30".to_string());
        store.set("city".to_string(), "NYC".to_string());

        assert_eq!(store.len(), 3);

        // Update one
        store.set("age".to_string(), "31".to_string());
        assert_eq!(store.len(), 3);
        assert_eq!(store.get("age"), Some("31".to_string()));

        // Delete one
        store.delete("city");
        assert_eq!(store.len(), 2);
        assert!(!store.exists("city"));

        // Check remaining
        assert!(store.exists("name"));
        assert!(store.exists("age"));
    }

    #[test]
    fn test_empty_key() {
        let mut store = KvStore::new();
        store.set("".to_string(), "empty_key".to_string());

        assert_eq!(store.get(""), Some("empty_key".to_string()));
        assert!(store.exists(""));
    }

    #[test]
    fn test_empty_value() {
        let mut store = KvStore::new();
        store.set("key1".to_string(), "".to_string());

        assert_eq!(store.get("key1"), Some("".to_string()));
        assert!(store.exists("key1"));
    }
}
