mod help;

use help::{USAGE, help};
use xfetch_layer_api::LayerCommand;

use crate::features::util::{self, json};
use crate::features::{FeatureResult, to_json};

use super::feature::Feature;

pub(crate) struct InterfacesFeature;

pub(crate) static FEATURE: InterfacesFeature = InterfacesFeature;

impl Feature for InterfacesFeature {
    fn name(&self) -> &'static str {
        "interfaces"
    }

    fn summary(&self) -> &'static str {
        "Network interfaces, addresses and link state"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "net interfaces".to_string(),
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
    let mut include_all = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json_output = true,
            "--all" => include_all = true,
            other => return Err(format!("unknown argument '{other}'\n\n{}", help())),
        }
    }
    let interfaces = netsrs::collect_interfaces()
        .map_err(|error| format!("cannot collect interfaces: {error}"))?;
    let visible = interfaces
        .iter()
        .filter(|interface| include_all || !interface.is_loopback())
        .collect::<Vec<_>>();
    if json_output {
        let values = visible.iter().map(|item| json::interface(item)).collect::<Vec<_>>();
        return Ok(FeatureResult::ok(to_json(&serde_json::Value::Array(values))?));
    }
    if visible.is_empty() {
        return Ok(FeatureResult::ok("no interfaces found\n"));
    }
    let mut lines = Vec::new();
    for interface in visible {
        let mac = interface.mac.as_deref().unwrap_or("-");
        let mtu = interface
            .mtu
            .map(|value| value.to_string())
            .unwrap_or_else(|| "-".to_string());
        lines.push(format!(
            "{}: {}, {}, mac {}, mtu {}",
            interface.name,
            interface.state,
            interface.kind.as_str(),
            mac,
            mtu
        ));
        if let Some(speed) = interface.speed_mbps {
            lines.push(format!("  speed: {speed} Mb/s"));
        }
        if interface.addresses.is_empty() {
            lines.push("  addresses: none".to_string());
        } else {
            let addresses = interface
                .addresses
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ");
            lines.push(format!("  addresses: {addresses}"));
        }
        if !interface.flags.is_empty() {
            lines.push(format!("  flags: {}", interface.flags.join(",")));
        }
    }
    Ok(FeatureResult::ok(lines.join("\n") + "\n"))
}
