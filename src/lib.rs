use std::fmt;
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VitalSample {
    pub sequence: u64,
    pub heart_rate_bpm: u16,
    pub spo2_percent: u8,
    pub temperature_c: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AlarmSeverity {
    Advisory,
    Warning,
    Critical,
}

impl fmt::Display for AlarmSeverity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AlarmSeverity::Advisory => write!(f, "advisory"),
            AlarmSeverity::Warning => write!(f, "warning"),
            AlarmSeverity::Critical => write!(f, "critical"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Alarm {
    pub severity: AlarmSeverity,
    pub code: &'static str,
    pub message: String,
}

#[derive(Clone, Copy, Debug)]
pub struct ClinicalLimits {
    pub min_heart_rate_bpm: u16,
    pub max_heart_rate_bpm: u16,
    pub min_spo2_percent: u8,
    pub max_temperature_c: f32,
}

impl Default for ClinicalLimits {
    fn default() -> Self {
        Self {
            min_heart_rate_bpm: 45,
            max_heart_rate_bpm: 130,
            min_spo2_percent: 92,
            max_temperature_c: 38.5,
        }
    }
}

pub trait VitalSensor {
    fn next_sample(&mut self) -> io::Result<Option<VitalSample>>;
}

pub struct SimulatedVitalSensor {
    index: usize,
    samples: Vec<VitalSample>,
}

impl SimulatedVitalSensor {
    pub fn demo() -> Self {
        Self {
            index: 0,
            samples: vec![
                VitalSample {
                    sequence: 1,
                    heart_rate_bpm: 76,
                    spo2_percent: 98,
                    temperature_c: 36.8,
                },
                VitalSample {
                    sequence: 2,
                    heart_rate_bpm: 138,
                    spo2_percent: 95,
                    temperature_c: 37.1,
                },
                VitalSample {
                    sequence: 3,
                    heart_rate_bpm: 42,
                    spo2_percent: 90,
                    temperature_c: 38.7,
                },
                VitalSample {
                    sequence: 4,
                    heart_rate_bpm: 82,
                    spo2_percent: 97,
                    temperature_c: 36.9,
                },
            ],
        }
    }
}

impl VitalSensor for SimulatedVitalSensor {
    fn next_sample(&mut self) -> io::Result<Option<VitalSample>> {
        let sample = self.samples.get(self.index).copied();
        self.index += usize::from(sample.is_some());
        Ok(sample)
    }
}

pub struct CsvVitalSensor {
    reader: BufReader<File>,
    sequence: u64,
}

impl CsvVitalSensor {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        Ok(Self {
            reader: BufReader::new(File::open(path)?),
            sequence: 0,
        })
    }
}

impl VitalSensor for CsvVitalSensor {
    fn next_sample(&mut self) -> io::Result<Option<VitalSample>> {
        let mut line = String::new();

        loop {
            line.clear();
            let bytes = self.reader.read_line(&mut line)?;
            if bytes == 0 {
                return Ok(None);
            }

            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }

            let fields: Vec<&str> = trimmed.split(',').map(str::trim).collect();
            if fields.len() != 3 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "expected csv row: heart_rate_bpm,spo2_percent,temperature_c",
                ));
            }

            self.sequence += 1;
            return Ok(Some(VitalSample {
                sequence: self.sequence,
                heart_rate_bpm: parse_field(fields[0], "heart_rate_bpm")?,
                spo2_percent: parse_field(fields[1], "spo2_percent")?,
                temperature_c: parse_field(fields[2], "temperature_c")?,
            }));
        }
    }
}

fn parse_field<T>(value: &str, name: &str) -> io::Result<T>
where
    T: std::str::FromStr,
{
    value.parse::<T>().map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("invalid numeric value for {name}: {value}"),
        )
    })
}

pub fn evaluate_sample(sample: &VitalSample, limits: ClinicalLimits) -> Vec<Alarm> {
    let mut alarms = Vec::new();

    if sample.heart_rate_bpm < limits.min_heart_rate_bpm {
        alarms.push(Alarm {
            severity: AlarmSeverity::Critical,
            code: "HR_LOW",
            message: format!(
                "heart rate {} bpm is below {} bpm",
                sample.heart_rate_bpm, limits.min_heart_rate_bpm
            ),
        });
    }

    if sample.heart_rate_bpm > limits.max_heart_rate_bpm {
        alarms.push(Alarm {
            severity: AlarmSeverity::Warning,
            code: "HR_HIGH",
            message: format!(
                "heart rate {} bpm is above {} bpm",
                sample.heart_rate_bpm, limits.max_heart_rate_bpm
            ),
        });
    }

    if sample.spo2_percent < limits.min_spo2_percent {
        alarms.push(Alarm {
            severity: AlarmSeverity::Critical,
            code: "SPO2_LOW",
            message: format!(
                "SpO2 {}% is below {}%",
                sample.spo2_percent, limits.min_spo2_percent
            ),
        });
    }

    if sample.temperature_c > limits.max_temperature_c {
        alarms.push(Alarm {
            severity: AlarmSeverity::Advisory,
            code: "TEMP_HIGH",
            message: format!(
                "temperature {:.1} C is above {:.1} C",
                sample.temperature_c, limits.max_temperature_c
            ),
        });
    }

    alarms
}

pub struct AuditLog {
    file: File,
}

impl AuditLog {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        Ok(Self {
            file: OpenOptions::new().create(true).append(true).open(path)?,
        })
    }

    pub fn record(
        &mut self,
        timestamp_ms: u128,
        sample: &VitalSample,
        alarms: &[Alarm],
    ) -> io::Result<()> {
        writeln!(
            self.file,
            "{}",
            render_telemetry_json(timestamp_ms, sample, alarms)
        )
    }
}

pub fn run_monitor<S: VitalSensor>(
    sensor: &mut S,
    limits: ClinicalLimits,
    audit_log: &mut AuditLog,
    interval: Duration,
    max_samples: Option<usize>,
) -> io::Result<()> {
    let mut processed = 0usize;

    while max_samples.is_none_or(|max| processed < max) {
        let Some(sample) = sensor.next_sample()? else {
            break;
        };

        let timestamp_ms = unix_timestamp_ms();
        let alarms = evaluate_sample(&sample, limits);
        audit_log.record(timestamp_ms, &sample, &alarms)?;
        println!("{}", render_telemetry_json(timestamp_ms, &sample, &alarms));

        processed += 1;
        if !interval.is_zero() {
            thread::sleep(interval);
        }
    }

    Ok(())
}

pub fn render_telemetry_json(timestamp_ms: u128, sample: &VitalSample, alarms: &[Alarm]) -> String {
    let alarm_json = alarms
        .iter()
        .map(|alarm| {
            format!(
                r#"{{"severity":"{}","code":"{}","message":"{}"}}"#,
                alarm.severity,
                alarm.code,
                escape_json(&alarm.message)
            )
        })
        .collect::<Vec<_>>()
        .join(",");

    format!(
        r#"{{"schema":"medical.vitals.v1","timestamp_ms":{},"sequence":{},"heart_rate_bpm":{},"spo2_percent":{},"temperature_c":{:.1},"alarms":[{}]}}"#,
        timestamp_ms,
        sample.sequence,
        sample.heart_rate_bpm,
        sample.spo2_percent,
        sample.temperature_c,
        alarm_json
    )
}

fn unix_timestamp_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}

fn escape_json(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_sample_has_no_alarms() {
        let sample = VitalSample {
            sequence: 1,
            heart_rate_bpm: 80,
            spo2_percent: 97,
            temperature_c: 36.9,
        };

        assert!(evaluate_sample(&sample, ClinicalLimits::default()).is_empty());
    }

    #[test]
    fn critical_low_oxygen_and_low_heart_rate_are_detected() {
        let sample = VitalSample {
            sequence: 1,
            heart_rate_bpm: 40,
            spo2_percent: 88,
            temperature_c: 37.0,
        };

        let alarms = evaluate_sample(&sample, ClinicalLimits::default());

        assert_eq!(alarms.len(), 2);
        assert!(alarms.iter().any(|alarm| alarm.code == "HR_LOW"));
        assert!(alarms.iter().any(|alarm| alarm.code == "SPO2_LOW"));
    }

    #[test]
    fn telemetry_output_is_json_lines_friendly() {
        let sample = VitalSample {
            sequence: 7,
            heart_rate_bpm: 142,
            spo2_percent: 94,
            temperature_c: 37.2,
        };
        let alarms = evaluate_sample(&sample, ClinicalLimits::default());

        let rendered = render_telemetry_json(1234, &sample, &alarms);

        assert!(rendered.starts_with(r#"{"schema":"medical.vitals.v1""#));
        assert!(rendered.contains(r#""code":"HR_HIGH""#));
        assert!(!rendered.contains('\n'));
    }
}
