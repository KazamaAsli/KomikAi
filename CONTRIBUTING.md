# Contributing

## Development Setup

### Prerequisites
- [Node.js](https://nodejs.org/) v18+
- [Rust](https://www.rust-lang.org/) (latest stable)
- Cargo (comes with Rust)

### Getting Started

```bash
# Clone the repository
git clone <repository-url>
cd komik-ai

# Install frontend dependencies
npm install

# Start development
npm run tauri dev
```

## Code Style

### Rust
- Run `cargo fmt` before committing
- Run `cargo clippy` and address all warnings
- Follow Rust API guidelines
- Use `tracing` macros instead of `println!`/`eprintln!`
- Prefer `AppResult<T>` over raw `Result<T, Error>`

### TypeScript / React
- Use TypeScript strict mode
- Follow existing component patterns
- Use Zustand for state management
- Use `invoke` from `@tauri-apps/api/core` for Tauri commands

## Pull Request Process

1. Create a feature branch from `master`
2. Make your changes
3. Run `cargo fmt && cargo clippy && cargo test`
4. Run `npm run build`
5. Test the application with `npm run tauri dev`
6. Submit a pull request with a clear description

## Project Conventions

### Database Migrations
- Add new migration files in `src-tauri/src/db/migrations/`
- Include both `CREATE TABLE` and `CREATE INDEX` statements
- Use `CREATE TABLE IF NOT EXISTS` for idempotency
- Name files with sequential prefixes: `001_`, `002_`, etc.

### Adding a New Tauri Command
1. Add the command function in `src-tauri/src/commands/`
2. Register it in `src-tauri/src/commands/mod.rs`
3. Add it to the `invoke_handler` in `src-tauri/src/lib.rs`
4. Call it from the frontend using `invoke()`

### Error Handling
- Define new error variants in `src-tauri/src/error.rs`
- Use `thiserror` for deriving error implementations
- Always return `AppResult<T>` from fallible functions
- Log errors with `tracing::error!` before returning
