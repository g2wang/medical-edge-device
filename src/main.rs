use medical_edge_device::{
    run_monitor, AuditLog, ClinicalLimits, CsvVitalSensor, SimulatedVitalSensor, VitalSensor,
};
use std::env;
use std::io;
use std::time::Duration;

const DEFAULT_AUDIT_LOG: &str = "/tmp/medical-edge-device-audit.jsonl";

#[derive(Debug)]
struct AppConfig {
    csv_path: Option<String>,
    audit_log_path: String,
    interval_ms: u64,
    max_samples: Option<usize>,
}

impl AppConfig {
    fn from_env() -> Result<Self, String> {
        let mut csv_path = None;
        let mut audit_log_path = DEFAULT_AUDIT_LOG.to_string();
        let mut interval_ms = 0;
        let mut max_samples = None;

        let mut args = env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--csv" => csv_path = Some(next_value(&mut args, "--csv")?),
                "--audit-log" => audit_log_path = next_value(&mut args, "--audit-log")?,
                "--interval-ms" => {
                    interval_ms = next_value(&mut args, "--interval-ms")?
                        .parse()
                        .map_err(|_| "--interval-ms must be an integer".to_string())?;
                }
                "--max-samples" => {
                    max_samples = Some(
                        next_value(&mut args, "--max-samples")?
                            .parse()
                            .map_err(|_| "--max-samples must be an integer".to_string())?,
                    );
                }
                "--help" | "-h" => return Err(usage()),
                unknown => return Err(format!("unknown argument: {unknown}\n\n{}", usage())),
            }
        }

        Ok(Self {
            csv_path,
            audit_log_path,
            interval_ms,
            max_samples,
        })
    }
}

fn next_value(args: &mut impl Iterator<Item = String>, name: &str) -> Result<String, String> {
    args.next()
        .ok_or_else(|| format!("missing value for {name}\n\n{}", usage()))
}

fn usage() -> String {
    format!(
        "Usage: medical-edge-device [--csv PATH] [--audit-log PATH] [--interval-ms N] [--max-samples N]\n\
         \n\
         Emits JSON-lines patient vitals and writes the same records to an append-only audit log.\n\
         Default audit log: {DEFAULT_AUDIT_LOG}"
    )
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = match AppConfig::from_env() {
        Ok(config) => config,
        Err(message) if message.starts_with("Usage:") => {
            println!("{message}");
            return Ok(());
        }
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(2);
        }
    };

    let mut audit_log = AuditLog::open(&config.audit_log_path)?;
    let interval = Duration::from_millis(config.interval_ms);
    let limits = ClinicalLimits::default();

    match config.csv_path {
        Some(path) => {
            let mut sensor = CsvVitalSensor::open(path)?;
            run(
                &mut sensor,
                limits,
                &mut audit_log,
                interval,
                config.max_samples,
            )?;
        }
        None => {
            let mut sensor = SimulatedVitalSensor::demo();
            run(
                &mut sensor,
                limits,
                &mut audit_log,
                interval,
                config.max_samples,
            )?;
        }
    }

    Ok(())
}

fn run<S: VitalSensor>(
    sensor: &mut S,
    limits: ClinicalLimits,
    audit_log: &mut AuditLog,
    interval: Duration,
    max_samples: Option<usize>,
) -> io::Result<()> {
    run_monitor(sensor, limits, audit_log, interval, max_samples)
}
