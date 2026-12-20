mod help;

use help::help;

use crate::features::util::{self, json};
use crate::features::{FeatureResult, to_json};

pub(crate) fn run(args: &[String], _cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(json_output) = util::parse_json_args(args, help)? else {
        return Ok(FeatureResult::ok(help()));
    };
    let config = netsrs::collect_dns()
        .map_err(|error| format!("cannot read DNS configuration: {error}"))?;
    if json_output {
        return Ok(FeatureResult::ok(to_json(&json::dns_config(&config))?));
    }
    let mut lines = Vec::new();
    if config.resolvers.is_empty() {
        lines.push("resolvers: none".to_string());
    } else {
        lines.push("resolvers:".to_string());
        for resolver in &config.resolvers {
            lines.push(format!("  {resolver}"));
        }
    }
    if !config.search.is_empty() {
        lines.push(format!("search: {}", config.search.join(" ")));
    }
    if !config.options.is_empty() {
        lines.push(format!("options: {}", config.options.join(" ")));
    }
    Ok(FeatureResult::ok(lines.join("\n") + "\n"))
}
