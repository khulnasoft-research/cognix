# Benchmark Scripts

Scripts for running performance benchmarks and evaluating cognix across different providers and models.

## Scripts

### run-benchmarks.sh
Runs Cognix benchmarks across multiple provider:model pairs and analyzes results.

**Prerequisites**: Cognix CLI built/installed, `jq` recommended.

```bash
./run-benchmarks.sh [options]
```

**Options**:
- `-p` provider:models
- `-s` suites
- `-o` output-dir
- `-d` debug mode

### parse-benchmark-results.sh
Analyzes a single benchmark JSON result file and identifies failures.

```bash
./parse-benchmark-results.sh path/to/benchmark-results.json
```

### bench-postprocess-scripts/
Python scripts for processing benchmark results:

- `generate_leaderboard.py` - Generates leaderboard CSV from `aggregate_metrics.csv` files
- `prepare_aggregate_metrics.py` - Creates `aggregate_metrics.csv` from `eval-results.json`
- `llm-judges/llm_judge.py` - Evaluates results using OpenAI API as judge (requires `OPENAI_API_KEY`)
- `llm-judges/calculate_final_scores_vibes.py` - Calculates final vibes evaluation scores
- `llm-judges/run_vibes_judge.sh` - Wrapper script for LLM judge post-processing
