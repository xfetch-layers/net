mod help;

use help::{USAGE, help};
use xfetch_layer_api::LayerCommand;

use crate::features::util::{self, json};
use crate::features::{FeatureResult, to_json};

use super::feature::Feature;

pub(crate) struct ReportFeature;

pub(crate) static FEATURE: ReportFeature = ReportFeature;

impl Feature for ReportFeature {
    fn name(&self) -> &'static str {
        "report"
    }

    fn summary(&self) -> &'static str {
        "Versioned local network snapshot report"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "net report".to_string(),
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
    let mut show_ssid = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "--show-ssid" => show_ssid = true,
            other => return Err(format!("unknown argument '{other}'\n\n{}", help())),
        }
    }
    let snapshot = netsrs::collect_snapshot();
    let report = netsrs::build_report(snapshot);
    if json_output {
        return Ok(FeatureResult::ok(to_json(&json::report(&report, show_ssid))?));
    }
    let snapshot = &report.snapshot;
    let lines = vec![
        format!("schema_version: {}", report.schema_version),
        format!("interfaces: {}", snapshot.interfaces.len()),
        format!("routes: {}", snapshot.routes.len()),
        format!("neighbors: {}", snapshot.neighbors.len()),
        format!("sockets: {}", snapshot.sockets.len()),
        format!("dns resolvers: {}", snapshot.dns.resolvers.len()),
        format!("hosts entries: {}", snapshot.hosts.len()),
        format!("traffic interfaces: {}", snapshot.traffic.len()),
        format!(
            "firewall: {} ({} rules, {})",
            snapshot.firewall.backend.as_str(),
            snapshot.firewall.rule_count,
            if snapshot.firewall.readable {
                "readable"
            } else {
                "unreadable"
            }
        ),
        format!("wireless: {}", snapshot.wireless.len()),
        format!("notes: {}", snapshot.notes.len()),
        "use --json for the full versioned snapshot".to_string(),
    ];
    Ok(FeatureResult::ok(lines.join("\n") + "\n"))
}
