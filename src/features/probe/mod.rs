mod help;

use help::{USAGE, help};
use xfetch_layer_api::LayerCommand;

use crate::features::util::{self, json};
use crate::features::{FeatureResult, to_json};

use super::feature::Feature;

pub(crate) struct ProbeFeature;

pub(crate) static FEATURE: ProbeFeature = ProbeFeature;

impl Feature for ProbeFeature {
    fn name(&self) -> &'static str {
        "probe"
    }

    fn summary(&self) -> &'static str {
        "Explicit bounded host resolution and TCP probe"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "net probe".to_string(),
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
    let mut port: Option<u16> = None;
    let mut timeout_ms = 2000u64;
    let mut hosts = Vec::new();
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json_output = true,
            "--tcp" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(format!("--tcp requires a port\n\n{}", help()));
                };
                port = Some(parse_port(value)?);
                index += 1;
            }
            value if value.starts_with("--tcp=") => {
                port = Some(parse_port(&value["--tcp=".len()..])?);
            }
            "--timeout-ms" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(format!("--timeout-ms requires a value\n\n{}", help()));
                };
                timeout_ms = parse_timeout(value)?;
                index += 1;
            }
            value if value.starts_with("--timeout-ms=") => {
                timeout_ms = parse_timeout(&value["--timeout-ms=".len()..])?;
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown argument '{other}'\n\n{}", help()));
            }
            value => hosts.push(value.to_string()),
        }
        index += 1;
    }
    if hosts.len() != 1 {
        return Err(format!("expected exactly one host\n\n{}", help()));
    }
    let target = netsrs::ProbeTarget {
        host: hosts.remove(0),
        port,
        timeout_ms,
    };
    let report = netsrs::probe(&target).map_err(|error| format!("probe failed: {error}"))?;
    let output = if json_output {
        to_json(&json::probe_report(&report))?
    } else {
        let mut lines = vec![format!(
            "resolved: {}",
            report
                .resolved
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        )];
        for attempt in &report.attempts {
            if attempt.connected {
                lines.push(format!(
                    "tcp {}: connected in {} ms",
                    attempt.address, attempt.elapsed_ms
                ));
            } else {
                lines.push(format!(
                    "tcp {}: failed after {} ms ({})",
                    attempt.address,
                    attempt.elapsed_ms,
                    attempt.error.as_deref().unwrap_or("error")
                ));
            }
        }
        lines.join("\n") + "\n"
    };
    if report.success {
        Ok(FeatureResult::ok(output))
    } else {
        Ok(FeatureResult::failed(output))
    }
}

fn parse_port(value: &str) -> Result<u16, String> {
    let parsed = value
        .parse::<u16>()
        .map_err(|_| format!("invalid --tcp port '{value}'\n\n{}", help()))?;
    if parsed == 0 {
        return Err(format!("--tcp port must be between 1 and 65535\n\n{}", help()));
    }
    Ok(parsed)
}

fn parse_timeout(value: &str) -> Result<u64, String> {
    let parsed = value
        .parse::<u64>()
        .map_err(|_| format!("invalid --timeout-ms value '{value}'\n\n{}", help()))?;
    if !(1..=60_000).contains(&parsed) {
        return Err(format!("--timeout-ms must be between 1 and 60000\n\n{}", help()));
    }
    Ok(parsed)
}
