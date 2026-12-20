mod help;

use help::{USAGE, help};
use xfetch_layer_api::LayerCommand;

use crate::features::util::{self, json};
use crate::features::{FeatureResult, to_json};

use super::feature::Feature;

pub(crate) struct WirelessFeature;

pub(crate) static FEATURE: WirelessFeature = WirelessFeature;

impl Feature for WirelessFeature {
    fn name(&self) -> &'static str {
        "wireless"
    }

    fn summary(&self) -> &'static str {
        "Local wireless link state"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "net wireless".to_string(),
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
    let links = netsrs::collect_wireless()
        .map_err(|error| format!("cannot collect wireless state: {error}"))?;
    if json_output {
        return Ok(FeatureResult::ok(to_json(&json::wireless_links(&links, show_ssid))?));
    }
    if links.is_empty() {
        return Ok(FeatureResult::ok("no wireless interfaces found\n"));
    }
    let mut lines = Vec::new();
    for link in &links {
        let mut line = format!("{}: status={}", link.interface, link.status);
        if let Some(value) = link.link_quality {
            line.push_str(&format!(" quality={value:.1}"));
        }
        if let Some(value) = link.signal_level_dbm {
            line.push_str(&format!(" signal={value:.0}dBm"));
        }
        if let Some(value) = link.noise_level_dbm {
            line.push_str(&format!(" noise={value:.0}dBm"));
        }
        if let Some(value) = link.channel {
            line.push_str(&format!(" channel={value}"));
        }
        if let Some(value) = link.tx_power_dbm {
            line.push_str(&format!(" txpower={value:.1}dBm"));
        }
        if let Some(ssid) = &link.ssid {
            if show_ssid {
                line.push_str(&format!(" ssid={ssid}"));
            } else {
                line.push_str(" ssid=<redacted>");
            }
        }
        if let Some(value) = link.discarded_packets {
            line.push_str(&format!(" discarded={value}"));
        }
        if let Some(value) = link.missed_beacons {
            line.push_str(&format!(" missed_beacons={value}"));
        }
        lines.push(line);
    }
    Ok(FeatureResult::ok(lines.join("\n") + "\n"))
}
