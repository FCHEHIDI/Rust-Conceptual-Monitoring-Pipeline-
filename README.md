# Rust Conceptual Monitoring Pipeline

![Monitoring Pipeline](assets/RustCMP.png)

Real-time metrics aggregation system in Rust: ingests streaming metrics, performs time-windowed aggregation, calculates statistics (min/max/avg), and detects anomalies (spikes/drops/missing data).

## 🎯 Features

- **Real-time metric ingestion** - Parse streaming metrics in custom format
- **Time-windowed aggregation** - Group metrics into 30-second windows
- **Statistical analysis** - Calculate min, max, avg, sum, count per window
- **Anomaly detection** - Detect spikes (>2x avg), drops (<0.5x avg), and missing data
- **Error handling** - Robust validation with detailed error reporting

## 📦 Architecture

```
src/
├── main.rs        # Entry point with stdin processing
├── types.rs       # Core data structures and error types
├── parser.rs      # Metric line parsing and validation
└── aggregator.rs  # Time-windowing and statistics calculation
```

## 🚀 Usage

### Build
```bash
cargo build --release
```

### Run with test data
```bash
cat test_metrics.txt | cargo run
```

### Input Format
```
metric=cpu_usage;host=server01;value=45.2;ts=2026-02-04T10:00:00Z
```

### Output Format
```
┌─────────────────────────────────────────────────────────
│ 📈 AGGREGATED WINDOW
├─────────────────────────────────────────────────────────
│ Metric:  cpu_usage
│ Host:    server01
│ Window:  10:00:00 → 10:00:30
├─────────────────────────────────────────────────────────
│ STATISTICS:
│   Count: 6
│   Min:   45.20
│   Max:   120.00
│   Avg:   63.23
│   Sum:   379.40
├─────────────────────────────────────────────────────────
│ ⚠️  ANOMALY DETECTED: Spike
└─────────────────────────────────────────────────────────
```

## 🧪 Testing

```bash
cargo test
```

## 📋 Design Decisions

- **30-second windows**: Balance between responsiveness and data aggregation
- **Strict validation**: Reject invalid metrics immediately (no DLQ for educational purposes)
- **In-memory buffering**: Suitable for demo; production would use persistent storage
- **Sequential processing**: Single-threaded for simplicity; can be parallelized

## 📚 Educational Goals

This project demonstrates:
- Event stream processing patterns
- Time-window algorithms
- Statistical aggregation
- Anomaly detection heuristics
- Rust error handling with `thiserror`
- DateTime manipulation with `chrono`

## 🔜 Future Enhancements

- [ ] Configurable window sizes
- [ ] More sophisticated anomaly detection (stddev-based)
- [ ] Dead letter queue for invalid metrics
- [ ] Async processing with Tokio
- [ ] Metrics export (Prometheus format)
- [ ] Web dashboard with real-time updates
