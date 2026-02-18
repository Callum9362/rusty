# 🦀 Rusty KV Store

A lightweight, educational key-value store implementation in Rust, built as a learning project to master Rust fundamentals.

## 📚 About This Project

This is a learning project designed to explore core Rust concepts through building a practical key-value store from the ground up. The project follows a phased approach, gradually adding complexity while maintaining clean, well-tested code.

## ✨ Features

### Phase 1: In-Memory Store ✅ (Current)
- **Core Operations**: `set`, `get`, `delete`, `exists`, `clear`
- **HashMap-based storage**: Fast O(1) lookups
- **Comprehensive test coverage**: 20+ unit and integration tests
- **Edge case handling**: Empty keys, Unicode support, special characters

### Coming Soon
- 📟 **Phase 2**: Interactive CLI interface
- 💾 **Phase 3**: Persistent storage with JSON serialization
- ⚡ **Phase 4**: Advanced features (TTL, transactions, search)
- 🚀 **Phase 5**: Thread-safety and performance optimization
- 🌐 **Phase 6**: TCP network interface

See [REQUIREMENTS.md](REQUIREMENTS.md) for the complete roadmap.

## 🚀 Quick Start

### Prerequisites
- Rust 1.70+ (install from [rustup.rs](https://rustup.rs/))

### Installation
```bash
git clone https://github.com/yourusername/rusty.git
cd rusty
cargo build
```

### Run Demo
```bash
cargo run
```

### Run Tests
```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_set_and_get
```

## 💻 Usage

```rust
use kvstore::KvStore;

fn main() {
    let mut store = KvStore::new();
    
    // Set a value
    store.set("user:1".to_string(), "Alice".to_string());
    
    // Get a value
    if let Some(value) = store.get("user:1") {
        println!("Found: {}", value);
    }
    
    // Check existence
    assert!(store.exists("user:1"));
    
    // Delete a key
    store.delete("user:1");
    
    // Clear all data
    store.clear();
}
```

## 🧪 Testing

The project follows Test-Driven Development (TDD) practices:

- **Unit Tests**: Located in `src/store.rs` - test individual functions
- **Integration Tests**: Located in `tests/` - test complete workflows

Current test coverage includes:
- Basic CRUD operations
- Edge cases (empty keys/values, non-existent keys)
- Unicode and special character support
- Large datasets (1000+ entries)
- Concurrent store independence

## 📖 Learning Resources

This project is designed for learning Rust. Key concepts covered:

- ✅ Ownership and borrowing
- ✅ HashMap collections
- ✅ Option and Result types
- ✅ Testing with `#[test]`
- 🔜 File I/O and serialization
- 🔜 Error handling patterns
- 🔜 CLI development
- 🔜 Concurrency and thread safety

### Recommended Reading
- [The Rust Book](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rustlings Exercises](https://github.com/rust-lang/rustlings)

## 📁 Project Structure

```
rusty/
├── Cargo.toml              # Dependencies and project metadata
├── README.md               # This file
├── REQUIREMENTS.md         # Detailed project roadmap
├── src/
│   ├── main.rs            # Demo application entry point
│   ├── lib.rs             # Library root
│   └── store.rs           # Core KvStore implementation
└── tests/
    └── integration_tests.rs  # Integration test suite
```

## 🤝 Contributing

This is a personal learning project, but suggestions and feedback are welcome! Feel free to:
- Open issues for bugs or suggestions
- Submit PRs with improvements
- Share your own learning journey

## 📝 License

This project is open source and available under the [MIT License](LICENSE).

## 🎯 Project Goals

1. **Learn Rust fundamentals** through hands-on practice
2. **Build a practical application** that solves a real problem
3. **Follow best practices** for Rust development
4. **Maintain high test coverage** with TDD approach
5. **Document the learning process** for others

## 🔮 Future Enhancements

See [REQUIREMENTS.md](REQUIREMENTS.md) for the complete roadmap. Highlights include:
- Command-line interface with REPL
- JSON-based persistence
- TTL (time-to-live) for keys
- Transaction support
- Network server with TCP protocol
- Thread-safe concurrent access

## 📊 Current Status

- **Phase 1**: ✅ Complete (In-memory store)
- **Phase 2**: 🚧 Not started (CLI interface)
- **Phase 3**: 📅 Planned (Persistence)
- **Phase 4**: 📅 Planned (Enhanced features)
- **Phase 5**: 📅 Planned (Performance)
- **Phase 6**: 📅 Planned (Network interface)

---

Built with 🦀 and ❤️ while learning Rust