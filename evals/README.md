# Evaluations

This directory contains evaluation and benchmarking tools for cognix.

## open-model-gym/

A benchmarking framework for evaluating cognix agent performance across different providers and models.

### Structure
- `config.yaml` - Benchmark configuration and model definitions
- `suite/` - Test suites and evaluation cases
- `mcp-harness/` - MCP-based test harness for running evaluations
- `Justfile` - Task runner for benchmark commands

### Usage

```bash
cd evals/open-model-gym

# Run benchmarks (requires cognix built)
just run

# View results
just summarize
```

### Adding New Evaluations
- Add test cases under `suite/`
- Update `config.yaml` with new model/provider pairs
- Document expected behavior and success criteria
