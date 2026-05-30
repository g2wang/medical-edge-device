# Embedded Linux Notes

This demo is intentionally small, but it is structured like software that could run on an embedded Linux medical edge device.

## Device Boundary

- `VitalSensor` is the hardware abstraction boundary.
- `SimulatedVitalSensor` keeps the demo runnable on a laptop.
- `CsvVitalSensor` stands in for a driver-facing ingestion path, such as `/dev/ttyS*`, I2C-backed user-space utilities, or an IPC feed from a vendor sensor daemon.

## Medical-Industry Concerns Demonstrated

- Deterministic alarm logic in `evaluate_sample`.
- Append-only JSON-lines audit log for traceability.
- Minimal runtime dependencies for smaller attack surface and easier cross-compilation.
- `systemd` unit with privilege restrictions suitable for embedded Linux deployments.
- Unit tests around alarm thresholds and telemetry rendering.

This is not certified medical software. It is a coding showcase for architecture, Rust safety, and embedded Linux deployment patterns.

## Cross-Compilation Sketch

For a 64-bit ARM Linux target:

```bash
rustup target add aarch64-unknown-linux-gnu
cargo build --release --target aarch64-unknown-linux-gnu
```

In a production device pipeline, pair this with a pinned Rust toolchain, an SBOM, signed artifacts, and hardware-in-the-loop tests.
