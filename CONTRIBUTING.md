# Contributing to vapor-core

Thank you for your interest in contributing to vapor-core! This document provides guidelines and instructions for contributing to the project.

## Code of Conduct

Be respectful and professional in all interactions. We're building this project together.

## Getting Started

1. **Fork the repository** on GitHub
2. **Clone your fork locally**:
   ```bash
   git clone https://github.com/YOUR_USERNAME/vapor-core.git
   cd vapor-core
   ```
3. **Add upstream remote**:
   ```bash
   git remote add upstream https://github.com/chichi-lyman/vapor-core.git
   ```

## Development Setup

### Requirements

- Rust 1.70+ (install from https://rustup.rs/)
- Linux environment
- Git

### Building Locally

```bash
cargo build
cargo test
cargo doc --open
```

## Making Changes

### Branch Naming

Use descriptive branch names:
- `feature/add-grpc-support`
- `fix/task-routing-bug`
- `docs/update-readme`

### Commit Messages

Write clear, concise commit messages:

```
Add support for agent health checks

- Implement health check endpoint
- Add configurable check intervals
- Update documentation

Fixes #42
```

### Code Style

Follow Rust conventions:

```bash
# Format your code
cargo fmt

# Lint for issues
cargo clippy -- -D warnings
```

### Testing

All contributions should include tests:

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_agent_creation
```

## Documentation

- Update README.md for user-facing changes
- Add doc comments to public APIs:
  ```rust
  /// Submits a task to the orchestrator for execution.
  ///
  /// # Arguments
  /// * `task` - The task to submit
  ///
  /// # Returns
  /// * `Ok(())` if successful
  /// * `Err(Error)` if submission fails
  pub async fn submit_task(&self, task: TaskRequest) -> Result<()> {
      // ...
  }
  ```

## Pull Request Process

1. **Sync with upstream**:
   ```bash
   git fetch upstream
   git rebase upstream/main
   ```

2. **Push your branch**:
   ```bash
   git push origin feature/your-feature
   ```

3. **Open a Pull Request** on GitHub with:
   - Clear description of changes
   - Reference to related issues (`Fixes #42`)
   - Test results (screenshot or log)

4. **Address feedback** from reviewers

5. **Squash commits** if requested:
   ```bash
   git rebase -i HEAD~3  # Interactive rebase
   ```

## Areas for Contribution

### High Priority

- [ ] Performance optimizations
- [ ] Additional test coverage
- [ ] Documentation improvements
- [ ] Bug fixes with test cases

### Medium Priority

- [ ] Feature enhancements (with discussion first)
- [ ] Example programs
- [ ] Platform support improvements

### Nice to Have

- [ ] Benchmarking tools
- [ ] Dashboard/UI prototype
- [ ] Educational tutorials

## Reporting Issues

Before reporting, search existing issues to avoid duplicates.

When reporting, include:

- **Environment**: Rust version, OS, CPU architecture
- **Reproduction steps**: Minimal example that shows the problem
- **Expected vs actual behavior**
- **Relevant logs or output**

Example:

```markdown
## Panic when submitting task with large payload

### Environment
- Rust 1.75.0
- Linux x86_64 (Ubuntu 22.04)
- vapor-core v0.1.0

### Steps to Reproduce
1. Create task with 1GB JSON payload
2. Call `submit_task()`
3. Observe panic

### Error
```
thread 'tokio-runtime-worker' panicked at 'allocation failed'
```

### Workaround
None currently known.
```

## Questions?

- Check existing issues and discussions
- Open a new discussion on GitHub
- Reach out to Chelsea Lyman (@chichi-lyman)

---

Thank you for contributing to vapor-core! 🚀
