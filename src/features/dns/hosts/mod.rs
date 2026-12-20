mod help;

use help::help;

use crate::features::util::{self, json};
use crate::features::{FeatureResult, to_json};

pub(crate) fn run(args: &[String], _cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(json_output) = util::parse_json_args(args, help)? else {
        return Ok(FeatureResult::ok(help()));
    };
    let entries = netsrs::collect_hosts()
        .map_err(|error| format!("cannot read hosts file: {error}"))?;
    if json_output {
        return Ok(FeatureResult::ok(to_json(&json::hosts(&entries))?));
    }
    if entries.is_empty() {
        return Ok(FeatureResult::ok("no hosts entries found\n"));
    }
    let lines = entries
        .iter()
        .map(|entry| format!("{} {}", entry.address, entry.names.join(" ")))
        .collect::<Vec<_>>();
    Ok(FeatureResult::ok(lines.join("\n") + "\n"))
}
