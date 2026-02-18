# Rust Key-Value Store - Requirements Document

## Project Overview
Build a tiny key-value store in Rust to learn fundamental concepts including data structures, file I/O, error handling, ownership, and CLI development.

## Learning Objectives
- Understand Rust's ownership and borrowing system
- Work with collections (HashMap)
- Implement error handling with Result types
- Perform file I/O and serialization
- Build a command-line interface
- Write tests and documentation
- Apply Rust best practices

---

## Phase 1: In-Memory Store (Foundation)
**Goal:** Create a basic in-memory key-value store with core operations

### Requirements
- **Data Structure:** Use `HashMap<String, String>` to store key-value pairs
- **Operations:**
  - `set(key, value)` - Insert or update a key-value pair
  - `get(key)` - Retrieve a value by key, return `Option<String>`
  - `delete(key)` - Remove a key-value pair, return success/failure
  - `exists(key)` - Check if a key exists
  - `clear()` - Remove all entries

### Success Criteria
- All operations work correctly
- Write unit tests for each operation
- Handle edge cases (empty keys, non-existent keys)
- Use proper Rust error handling (Result, Option)

### Rust Concepts Covered
- Ownership and borrowing
- HashMap usage
- Option and Result types
- Basic testing with `#[test]`

---

## Phase 2: CLI Interface
**Goal:** Add a command-line interface to interact with the store

### Requirements
- **Commands:**
  - `set <key> <value>` - Store a key-value pair
  - `get <key>` - Retrieve and print a value
  - `delete <key>` - Remove a key
  - `list` - Show all keys (or all key-value pairs)
  - `clear` - Clear all data
  - `exit` or `quit` - Exit the program

- **Interactive Mode:** REPL-style interface that accepts commands
- **Error Messages:** User-friendly error messages for invalid commands

### Success Criteria
- User can interact with the store via terminal
- Commands are parsed correctly
- Helpful error messages for invalid input
- Clean, intuitive UX

### Rust Concepts Covered
- String manipulation and parsing
- Pattern matching
- Using external crates (`clap` or manual arg parsing)
- stdin/stdout handling

---

## Phase 3: Persistence (File Storage)
**Goal:** Save data to disk and load it on startup

### Requirements
- **Serialization:** Store data in a file format (JSON or custom format)
- **Auto-save:** Save to disk after each write operation (set/delete/clear)
- **Auto-load:** Load existing data when program starts
- **File Path:** Configurable storage file location (default: `./data/store.json`)

### Implementation Options
- **Option A (Easier):** Use `serde_json` for JSON serialization
- **Option B (Learning):** Implement custom text format (e.g., `key=value\n`)

### Success Criteria
- Data persists across program restarts
- Handles file not found gracefully (creates new store)
- Handles corrupted files with proper error messages
- Write integration tests that verify persistence

### Rust Concepts Covered
- File I/O (`std::fs`)
- Serialization with `serde`
- Error propagation with `?` operator
- Path handling

---

## Phase 4: Enhanced Features
**Goal:** Add advanced features to make the store more robust

### Requirements (Pick 2-3)

#### A. TTL (Time-To-Live)
- Allow setting expiration time for keys
- Automatically remove expired keys
- Command: `set <key> <value> --ttl <seconds>`

#### B. Data Types
- Support multiple value types: String, Integer, List, Set
- Type-specific operations (e.g., list append, increment integer)
- Store type information with values

#### C. Transactions
- Begin transaction: `begin`
- Commit transaction: `commit`
- Rollback transaction: `rollback`
- Changes only persist on commit

#### D. Search/Filter
- List keys matching a pattern: `keys <pattern>`
- Filter by value: `find <value>`
- Count operations: `count`

#### E. Batch Operations
- Import from file: `import <filepath>`
- Export to file: `export <filepath>`
- Bulk delete: `delete-pattern <pattern>`

### Success Criteria
- Choose features that interest you
- Implement with proper error handling
- Add comprehensive tests
- Update documentation

### Rust Concepts Covered
- Enums for value types
- Traits for common behavior
- Advanced pattern matching
- DateTime handling (chrono crate)
- Regular expressions (regex crate)

---

## Phase 5: Performance & Safety
**Goal:** Optimize and add concurrency support

### Requirements

#### A. Thread Safety
- Make store thread-safe using `Arc<Mutex<>>` or `RwLock`
- Allow concurrent reads
- Ensure write safety

#### B. Performance Optimization
- Implement append-only log for faster writes
- Add periodic compaction to remove old entries
- Benchmark operations

#### C. Memory Management
- Implement maximum store size limit
- Add eviction policy (LRU, LFU, or random)
- Monitor memory usage

### Success Criteria
- Store can be safely shared between threads
- Write benchmarks showing performance
- Document trade-offs made
- Add stress tests

### Rust Concepts Covered
- Concurrency primitives (Arc, Mutex, RwLock)
- Thread spawning and joining
- Benchmarking with `criterion`
- Unsafe code (if needed)

---

## Phase 6: Network Interface (Advanced)
**Goal:** Add TCP server to make it a real database

### Requirements
- **TCP Server:** Listen for connections on configurable port
- **Protocol:** Define simple text protocol or use Redis-compatible commands
- **Multiple Clients:** Handle concurrent client connections
- **Client Library:** Optional Rust client library

### Success Criteria
- Clients can connect via telnet or custom client
- Multiple clients can use the store simultaneously
- Implement proper connection handling and cleanup
- Add authentication (optional)

### Rust Concepts Covered
- Async/await with `tokio`
- TCP networking (`std::net` or `tokio::net`)
- Protocol design
- Error handling in async context

---

## Project Structure

```
rusty/
├── Cargo.toml              # Dependencies and metadata
├── README.md               # Project documentation
├── REQUIREMENTS.md         # This file
├── data/                   # Storage directory (gitignored)
│   └── store.json
├── src/
│   ├── main.rs            # Entry point
│   ├── lib.rs             # Library root
│   ├── store.rs           # Core KV store implementation
│   ├── cli.rs             # CLI interface
│   ├── persistence.rs     # File I/O and serialization
│   └── error.rs           # Custom error types
├── tests/
│   ├── integration_tests.rs
│   └── persistence_tests.rs
└── benches/               # Performance benchmarks
    └── store_bench.rs
```

---

## Recommended Dependencies

### Phase 1-2
```toml
[dependencies]
# None required for basic version
```

### Phase 3
```toml
[dependencies]
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
```

### Phase 4+
```toml
[dependencies]
clap = { version = "4.0", features = ["derive"] }  # Better CLI parsing
chrono = "0.4"                                      # DateTime for TTL
regex = "1.0"                                       # Pattern matching
```

### Phase 5
```toml
[dev-dependencies]
criterion = "0.5"                                   # Benchmarking
```

### Phase 6
```toml
[dependencies]
tokio = { version = "1.0", features = ["full"] }   # Async runtime
```

---

## Testing Strategy

### Unit Tests
- Test each store operation in isolation
- Test edge cases and error conditions
- Test helper functions

### Integration Tests
- Test CLI command parsing and execution
- Test persistence (save and load)
- Test full user workflows

### Property Tests (Advanced)
- Use `proptest` or `quickcheck` for property-based testing
- Verify invariants hold for random inputs

---

## Milestones & Estimated Time

| Phase | Milestone | Estimated Time |
|-------|-----------|----------------|
| 1 | Basic in-memory store working | 2-4 hours |
| 2 | Interactive CLI completed | 3-5 hours |
| 3 | Data persists to disk | 4-6 hours |
| 4 | 2-3 enhanced features added | 6-10 hours |
| 5 | Thread-safe with benchmarks | 6-8 hours |
| 6 | Network server functional | 8-12 hours |

**Total:** 29-45 hours (spread over weeks/months as learning project)

---

## Learning Resources

### Official Rust Resources
- [The Rust Book](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rustlings Exercises](https://github.com/rust-lang/rustlings)

### Relevant Chapters
- Ownership (Chapter 4)
- Error Handling (Chapter 9)
- Testing (Chapter 11)
- Collections (Chapter 8)
- Concurrency (Chapter 16)

### Similar Projects for Inspiration
- [Redis](https://redis.io/) - Industry-standard key-value store
- [Bitcask](https://github.com/basho/bitcask) - Log-structured storage
- [Mini-Redis](https://github.com/tokio-rs/mini-redis) - Tokio tutorial project

---

## Success Metrics

By the end of this project, you will have:
- ✅ A working key-value store with persistence
- ✅ Solid understanding of Rust ownership and borrowing
- ✅ Experience with error handling and testing in Rust
- ✅ A portfolio project demonstrating Rust skills
- ✅ Foundation for building more complex systems

---

## Next Steps

1. **Start with Phase 1** - Don't skip ahead!
2. **Write tests first** - Practice TDD
3. **Commit frequently** - Track your progress
4. **Read compiler errors carefully** - They're helpful!
5. **Refactor as you learn** - Code quality improves with experience
6. **Ask for help** - Rust community is friendly!

Good luck with your Rust learning journey! 🦀