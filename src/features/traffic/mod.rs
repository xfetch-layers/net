mod help;

use std::time::{Duration, Instant};

use help::{USAGE, help};
use xfetch_layer_api::LayerCommand;

use crate::features::util::{self, json};
use crate::features::{FeatureResult, to_json};

use super::feature::Feature;

pub(crate) struct TrafficFeature;

pub(crate) static FEATURE: TrafficFeature = TrafficFeature;

impl Feature for TrafficFeature {
    fn name(&self) -> &'static str {
        "traffic"
    }

    fn summary(&self) -> &'static str {
        "Interface traffic counters and rates"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "net traffic".to_string(),
            description: self.summary().to_string(),
            usage: USAGE.to_string(),
        }
    }
}

fn execute(args: &[String], _cwd: Option<&str>) -> Result<FeatureResult, String> {
    if args.iter().any(|arg| util::is_help(arg)) {
        return Ok(FeatureResult::ok(help()));
    }
    let mut json_output = false;
    let mut sample_ms: Option<u64> = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json_output = true,
            "--sample-ms" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(format!("--sample-ms requires a value\n\n{}", help()));
                };
                sample_ms = Some(parse_sample(value)?);
                index += 1;
            }
            value if value.starts_with("--sample-ms=") => {
                sample_ms = Some(parse_sample(&value["--sample-ms=".len()..])?);
            }
            other => return Err(format!("unknown argument '{other}'\n\n{}", help())),
        }
        index += 1;
    }
    if let Some(milliseconds) = sample_ms {
        let before = netsrs::collect_traffic()
            .map_err(|error| format!("cannot collect traffic counters: {error}"))?;
        let start = Instant::now();
        std::thread::sleep(Duration::from_millis(milliseconds));
        let elapsed = start.elapsed().as_millis();
        let after = netsrs::collect_traffic()
            .map_err(|error| format!("cannot collect traffic counters: {error}"))?;
        let rates = netsrs::traffic_rates(&before, &after, elapsed);
        if json_output {
            return Ok(FeatureResult::ok(to_json(&json::traffic_rates(&rates))?));
        }
        if rates.is_empty() {
            return Ok(FeatureResult::ok("no traffic counters found\n"));
        }
        let lines = rates
            .iter()
            .map(|rate| {
                format!(
                    "{}: rx {:.1} B/s tx {:.1} B/s rx {:.1} pkt/s tx {:.1} pkt/s",
                    rate.interface,
                    rate.rx_bytes_per_sec,
                    rate.tx_bytes_per_sec,
                    rate.rx_packets_per_sec,
                    rate.tx_packets_per_sec
                )
            })
            .collect::<Vec<_>>();
        return Ok(FeatureResult::ok(lines.join("\n") + "\n"));
    }
    let counters = netsrs::collect_traffic()
        .map_err(|error| format!("cannot collect traffic counters: {error}"))?;
    if json_output {
        return Ok(FeatureResult::ok(to_json(&json::traffic_counters(&counters))?));
    }
    if counters.is_empty() {
        return Ok(FeatureResult::ok("no traffic counters found\n"));
    }
    let lines = counters
        .iter()
        .map(|counter| {
            format!(
                "{}: rx bytes={} packets={} errors={} dropped={} tx bytes={} packets={} errors={} dropped={}",
                counter.interface,
                counter.rx_bytes,
                counter.rx_packets,
                counter.rx_errors,
                counter.rx_dropped,
                counter.tx_bytes,
                counter.tx_packets,
                counter.tx_errors,
                counter.tx_dropped
            )
        })
        .collect::<Vec<_>>();
    Ok(FeatureResult::ok(lines.join("\n") + "\n"))
}

fn parse_sample(value: &str) -> Result<u64, String> {
    let parsed = value
        .parse::<u64>()
        .map_err(|_| format!("invalid --sample-ms value '{value}'\n\n{}", help()))?;
    if !(100..=10_000).contains(&parsed) {
        return Err(format!("--sample-ms must be between 100 and 10000\n\n{}", help()));
    }
    Ok(parsed)
}
