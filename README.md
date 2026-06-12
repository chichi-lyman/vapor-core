# vapor-core

Advanced multi-agent orchestration and sovereign intelligence framework, developed by Chelsea Lyman.

## Overview

`vapor-core` is a high-performance, asynchronous Rust framework for coordinating parallel task execution across local and distributed systems. It provides:

- **Multi-agent orchestration** - Coordinate multiple concurrent agents handling workloads
- **Resource-aware scheduling** - Automatic task routing based on CPU and memory utilization
- **Persistent state management** - SQLite-backed durability for agent state and task history
- **System metrics collection** - Real-time monitoring of CPU and memory usage
- **Clean async/await architecture** - Built on Tokio for non-blocking execution

## Project Goals

1. Build a lightweight orchestration runtime suitable for automation architects
2. Provide built-in observability and state persistence
3. Support local execution with optional external mesh offloading under high load
4. Maintain a clean, production-ready codebase with comprehensive tests

## Quick Start

### Prerequisites

- Rust 1.70+ (install from https://rustup.rs/)
- Linux environment (tested on x86_64)

### Installation

Clone and build the project:

```bash
git clone https://github.com/chichi-lyman/vapor-core.git
cd vapor-core
cargo build --release
```

### Running the Example

```bash
cargo run
```

This will:
1. Create a local SQLite database (`vapor_state.db`)
2. Register two worker agents
3. Submit sample tasks
4. Display system metrics
5. Gracefully shutdown

## Architecture

```
┌─────────────────────────────────────────────┐
│         Orchestrator                        │
│  ┌──────────────┐      ┌──────────────┐   │
│  │   Agent 1    │      │   Agent 2    │   │
│  └──────────────┘      └──────────────┘   │
│         │                    │             │
│  ┌──────────────────────────────────────┐ │
│  │  Task Queue & Message Router          │ │
│  └──────────────────────────────────────┘ │
│         │                    │             │
│  ┌──────────────────────────────────────┐ │
│  │  Metrics Collector                    │ │
│  │  (CPU/Memory Monitoring)              │ │
│  └──────────────────────────────────────┘ │
│         │                    │             │
│  ┌──────────────────────────────────────┐ │
│  │  State Manager (SQLite)               │ │
│  │  (Persistence & Recovery)             │ │
│  └──────────────────────────────────────┘ │
└─────────────────────────────────────────────┘
```

### Core Modules

- **`agent.rs`** - Agent abstraction and inter-agent messaging
- **`orchestrator.rs`** - Task routing and agent coordination
- **`state.rs`** - Persistent state management using SQLite
- **`metrics.rs`** - System resource monitoring
- **`error.rs`** - Error handling types

## Development

### Running Tests

```bash
cargo test
```

### Building Documentation

```bash
cargo doc --open
```

### Code Style

This project follows standard Rust conventions. Format with:

```bash
cargo fmt
```

Lint with:

```bash
cargo clippy
```

## API Examples

### Creating and Registering Agents

```rust
use vapor_core::{Orchestrator, Agent};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let orchestrator = Orchestrator::new("vapor.db");
    
    let (agent, _tx) = Agent::new("worker-1", 10);
    orchestrator.register_agent(agent).await?;
    
    Ok(())
}
```

### Submitting Tasks

```rust
use vapor_core::orchestrator::TaskRequest;

let task = TaskRequest {
    id: "task-1".to_string(),
    name: "compute".to_string(),
    payload: serde_json::json!({ "input": 42 }),
};

orchestrator.submit_task(task).await?;
```

### Monitoring System Load

```rust
let metrics = orchestrator.get_metrics().await;
println!("CPU Usage: {:.2}%", metrics.cpu_usage);
println!("Memory: {:.2}%", 
    (metrics.memory_usage_bytes as f32 / metrics.total_memory_bytes as f32) * 100.0
);
```

## Contributing

Contributions are welcome! Please:

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

For detailed contribution guidelines, see [CONTRIBUTING.md](CONTRIBUTING.md).

## License

This project is licensed under the **Apache License 2.0** - see the [LICENSE](LICENSE) file for details.

## Author

**Chelsea Lyman** - [GitHub](https://github.com/chichi-lyman)

## Roadmap

- [ ] Web-based dashboard for orchestrator monitoring
- [ ] gRPC interface for remote agent communication
- [ ] Kubernetes integration for distributed deployments
- [ ] Performance benchmarking suite
- [ ] Advanced scheduling strategies (priority queues, fair-share)
- [ ] Failure detection and recovery mechanisms

## Support

For issues, questions, or suggestions, please open a [GitHub Issue](https://github.com/chichi-lyman/vapor-core/issues).

---

Built with ❤️ using Rust and Tokio
