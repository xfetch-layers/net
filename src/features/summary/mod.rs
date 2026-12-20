mod help;

use help::{USAGE, help};
use xfetch_layer_api::LayerCommand;

use crate::features::util::{self, json};
use crate::features::{FeatureResult, to_json};

use super::feature::Feature;

pub(crate) struct SummaryFeature;

pub(crate) static FEATURE: SummaryFeature = SummaryFeature;

impl Feature for SummaryFeature {
    fn name(&self) -> &'static str {
        "summary"
    }

    fn summary(&self) -> &'static str {
        "Consolidated local network snapshot"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "net summary".to_string(),
            description: self.summary().to_string(),
            usage: USAGE.to_string(),
        }
    }
}

fn execute(args: &[String], _cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(json_output) = util::parse_json_args(args, help)? else {
        return Ok(FeatureResult::ok(help()));
    };
    let snapshot = netsrs::collect_snapshot();
    let summary = netsrs::summarize(&snapshot);
    if json_output {
        return Ok(FeatureResult::ok(to_json(&json::summary(&snapshot, &summary))?));
    }
    let mut lines = Vec::new();
    lines.push(format!(
        "interfaces: {} ({} up, {} ipv4, {} ipv6)",
        summary.interface_count,
        summary.interfaces_up,
        summary.ipv4_addresses,
        summary.ipv6_addresses
    ));
    if summary.default_routes.is_empty() {
        lines.push("default route: none".to_string());
    } else {
        for route in &summary.default_routes {
            lines.push(format!("default route: {route}"));
        }
    }
    if snapshot.dns.resolvers.is_empty() {
        lines.push("dns: none".to_string());
    } else {
        let resolvers = snapshot
            .dns
            .resolvers
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(format!("dns: {resolvers}"));
    }
    lines.push(format!("neighbors: {}", summary.neighbor_count));
    lines.push(format!(
        "sockets: {} listening, {} established",
        summary.listening_count, summary.established_count
    ));
    lines.push(format!("wireless: {}", summary.wireless_count));
    lines.push(format!(
        "firewall: {} ({}, {} rules)",
        summary.firewall_backend,
        if summary.firewall_readable {
            "readable"
        } else {
            "unreadable"
        },
        summary.firewall_rule_count
    ));
    if summary.note_count > 0 {
        lines.push(format!("notes: {}", summary.note_count));
        for note in &snapshot.notes {
            lines.push(format!("  - {note}"));
        }
    }
    Ok(FeatureResult::ok(lines.join("\n") + "\n"))
}
