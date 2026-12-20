mod help;

use help::help;

use crate::features::review::render;

use crate::features::util;

pub(crate) fn run(args: &[String], _cwd: Option<&str>) -> Result<crate::features::FeatureResult, String> {
    let Some(json_output) = util::parse_json_args(args, help)? else {
        return Ok(crate::features::FeatureResult::ok(help()));
    };
    let snapshot = netsrs::collect_basic_snapshot();
    let diagnostics = netsrs::review::config::check_config(&snapshot);
    render::render("config", &diagnostics, json_output)
}
