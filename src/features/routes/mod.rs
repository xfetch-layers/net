mod help;

use help::{USAGE, help};
use netsrs::IpVersion;
use xfetch_layer_api::LayerCommand;

use crate::features::util::{self, json};
use crate::features::{FeatureResult, to_json};

use super::feature::Feature;

pub(crate) struct RoutesFeature;

pub(crate) static FEATURE: RoutesFeature = RoutesFeature;

impl Feature for RoutesFeature {
    fn name(&self) -> &'static str {
        "routes"
    }

    fn summary(&self) -> &'static str {
        "Routing tables and default gateways"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "net routes".to_string(),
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
    let routes = netsrs::collect_routes().map_err(|error| format!("cannot collect routes: {error}"))?;
    let visible = routes
        .iter()
        .filter(|route| family.is_none_or(|wanted| route.family == wanted))
        .collect::<Vec<_>>();
    if json_output {
        let values = visible.iter().map(|route| json::route(route)).collect::<Vec<_>>();
        return Ok(FeatureResult::ok(to_json(&serde_json::Value::Array(values))?));
    }
    if visible.is_empty() {
        return Ok(FeatureResult::ok("no routes found\n"));
    }
    let mut lines = Vec::new();
    for route in visible {
        let gateway = route
            .gateway
            .map(|gateway| gateway.to_string())
            .unwrap_or_else(|| "direct".to_string());
        if route.is_default() {
            lines.push(format!(
                "{} default via {} dev {}",
                route.family, gateway, route.interface
            ));
        } else {
            lines.push(format!(
                "{} {} via {} dev {}",
                route.family, route.destination, gateway, route.interface
            ));
        }
        if let Some(metric) = route.metric
            && let Some(last) = lines.last_mut()
        {
            last.push_str(&format!(" metric {metric}"));
        }
    }
    Ok(FeatureResult::ok(lines.join("\n") + "\n"))
}
