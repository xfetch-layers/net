mod help;

use help::{USAGE, help};
use xfetch_layer_api::LayerCommand;

use crate::features::util::{self, json};
use crate::features::{FeatureResult, to_json};

use super::feature::Feature;

pub(crate) struct FirewallFeature;

pub(crate) static FEATURE: FirewallFeature = FirewallFeature;

impl Feature for FirewallFeature {
    fn name(&self) -> &'static str {
        "firewall"
    }

    fn summary(&self) -> &'static str {
        "Read-only local firewall state"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "net firewall".to_string(),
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
    let mut include_rules = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "--rules" => include_rules = true,
            other => return Err(format!("unknown argument '{other}'\n\n{}", help())),
        }
    }
    let status = netsrs::collect_firewall(include_rules)
        .map_err(|error| format!("cannot collect firewall state: {error}"))?;
    if json_output {
        return Ok(FeatureResult::ok(to_json(&json::firewall(&status))?));
    }
    let mut lines = vec![
        format!("backend: {}", status.backend.as_str()),
        format!("readable: {}", if status.readable { "yes" } else { "no" }),
        format!("rules: {}", status.rule_count),
    ];
    for policy in &status.policies {
        lines.push(format!(
            "policy {}/{}: {}",
            policy.table, policy.chain, policy.verdict
        ));
    }
    if include_rules {
        for rule in &status.rules {
            let action = rule.action.as_deref().unwrap_or("-");
            lines.push(format!(
                "rule {}/{} [{}] {}",
                rule.table, rule.chain, action, rule.description
            ));
        }
    }
    if let Some(note) = &status.note {
        lines.push(format!("note: {note}"));
    }
    Ok(FeatureResult::ok(lines.join("\n") + "\n"))
}
