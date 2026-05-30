# Medical Edge Device Rust Demo

This Rust project showcases an embedded Linux service for a medical-industry edge device. It simulates a patient vital-signs monitor that reads heart rate, SpO2, and temperature samples, evaluates clinical alarm thresholds, emits JSON-lines telemetry, and writes an append-only audit log.

The goal is to demonstrate practical Rust patterns for embedded Linux:

- hardware abstraction with a `VitalSensor` trait
- deterministic clinical threshold evaluation
- dependency-light binary suitable for cross-compilation
- JSON-lines telemetry for gateways or local collectors
- append-only audit logging for traceability
- `systemd` deployment hardening example

This is a technical showcase, not certified medical software.

## Run

From this directory:

```bash
cargo run
```

Run against the included CSV input:

```bash
cargo run -- --csv config/sample-vitals.csv --audit-log /tmp/medical-edge-device-audit.jsonl
```

Limit samples and add an interval, like a device polling loop:

```bash
cargo run -- --max-samples 3 --interval-ms 1000
```

## Test

```bash
cargo test
```

## Output

The service emits one JSON object per line:

```json
{"schema":"medical.vitals.v1","timestamp_ms":1234,"sequence":3,"heart_rate_bpm":43,"spo2_percent":90,"temperature_c":38.8,"alarms":[{"severity":"critical","code":"HR_LOW","message":"heart rate 43 bpm is below 45 bpm"}]}
```

The same records are appended to the audit log, defaulting to:

```text
/tmp/medical-edge-device-audit.jsonl
```

## Deployment

See `deploy/medical-edge-device.service` for a sample `systemd` unit and `docs/embedded-linux-notes.md` for embedded Linux notes.
