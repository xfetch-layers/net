mod help;

use help::{USAGE, help};
use netsrs::IpVersion;
use xfetch_layer_api::LayerCommand;

use crate::features::util::{self, json};
use crate::features::{FeatureResult, to_json};

use super::feature::Feature;

pub(crate) struct NeighborsFeature;

pub(crate) static FEATURE: NeighborsFeature = NeighborsFeature;

impl Feature for NeighborsFeature {
    fn name(&self) -> &'static str {
        "neighbors"
    }

    fn summary(&self) -> &'static str {
        "ARP and NDP neighbor cache entries"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "net neighbors".to_string(),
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
    let mut family: Option<IpVersion> = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--json" => json_output = true,
            "--family" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(format!("--family requires a value\n\n{}", help()));
                };
                family = Some(IpVersion::parse(value).map_err(|error| error.to_string())?);
                index += 1;
            }
            value if value.starts_with("--family=") => {
                let parsed = IpVersion::parse(&value["--family=".len()..])
                    .map_err(|error| error.to_string())?;
                family = Some(parsed);
            }
            other => return Err(format!("unknown argument '{other}'\n\n{}", help())),
        }
        index += 1;
    }
    let neighbors = netsrs::collect_neighbors()
        .map_err(|error| format!("cannot collect neighbors: {error}"))?;
    let visible = neighbors
        .iter()
        .filter(|neighbor| family.is_none_or(|wanted| neighbor.family == wanted))
        .collect::<Vec<_>>();
    if json_output {
        let values = visible
            .iter()
            .map(|neighbor| json::neighbor(neighbor))
            .collect::<Vec<_>>();
        return Ok(FeatureResult::ok(to_json(&serde_json::Value::Array(values))?));
    }
    if visible.is_empty() {
        return Ok(FeatureResult::ok("no neighbors found\n"));
    }
    let mut lines = Vec::new();
    for neighbor in visible {
        lines.push(format!(
            "{} dev {} lladdr {} {}",
            neighbor.address,
            neighbor.interface,
            neighbor.mac.as_deref().unwrap_or("-"),
            neighbor.state
        ));
    }
    Ok(FeatureResult::ok(lines.join("\n") + "\n"))
}
