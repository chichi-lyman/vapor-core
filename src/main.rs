// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Chelsea Lyman

use vapor_core::{Orchestrator, Agent, orchestrator::TaskRequest};
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    tracing::info!("=== Vapor Core Orchestrator ===");

    // Create orchestrator with local database
    let orchestrator = Orchestrator::new("vapor_state.db");

    // Create and register agents
    let (agent1, _tx1) = Agent::new("worker-1", 10);
    let (agent2, _tx2) = Agent::new("worker-2", 10);

    orchestrator.register_agent(agent1).await?;
    orchestrator.register_agent(agent2).await?;

    tracing::info!("Agents registered: {}", orchestrator.agent_count().await);

    // Submit some example tasks
    for i in 0..3 {
        let task = TaskRequest {
            id: format!("task-{}", i),
            name: format!("sample_task_{}", i),
            payload: serde_json::json!({ "iteration": i }),
        };

        orchestrator.submit_task(task).await?;
    }

    // Check system metrics
    let metrics = orchestrator.get_metrics().await;
    tracing::info!(
        cpu_usage = %metrics.cpu_usage,
        memory_pct = %((metrics.memory_usage_bytes as f32 / metrics.total_memory_bytes as f32) * 100.0),
        "System metrics"
    );

    // Graceful shutdown
    orchestrator.shutdown().await?;
    tracing::info!("Orchestrator shutdown complete");

    Ok(())
}
