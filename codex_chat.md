Created a new Rust project at [medical-edge-device](/Users/guangdewang/github/flink-demo/medical-edge-device/README.md) showcasing an embedded Linux medical edge device service.

What’s included:
- Patient vitals monitor binary with simulated and CSV-backed sensors
- `VitalSensor` trait as the hardware abstraction boundary
- Clinical alarm evaluation for heart rate, SpO2, and temperature
- JSON-lines telemetry output plus append-only audit logging
- Sample vitals data at [sample-vitals.csv](/Users/guangdewang/github/flink-demo/medical-edge-device/config/sample-vitals.csv)
- Hardened sample `systemd` unit at [medical-edge-device.service](/Users/guangdewang/github/flink-demo/medical-edge-device/deploy/medical-edge-device.service)
- Embedded Linux notes at [embedded-linux-notes.md](/Users/guangdewang/github/flink-demo/medical-edge-device/docs/embedded-linux-notes.md)
- Root [README.md](/Users/guangdewang/github/flink-demo/README.md) updated to mention the Rust showcase

Verification passed:
- `cargo fmt --check`
- `cargo test`
- `cargo clippy -- -D warnings`
- Sample run with `cargo run -- --csv config/sample-vitals.csv --audit-log /tmp/medical-edge-device-demo.jsonl --max-samples 2`
