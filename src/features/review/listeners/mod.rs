mod help;

use help::help;

use crate::features::review::render;

use crate::features::util;

pub(crate) fn run(args: &[String], _cwd: Option<&str>) -> Result<crate::features::FeatureResult, String> {
    let Some(json_output) = util::parse_json_args(args, help)? else {
        return Ok(crate::features::FeatureResult::ok(help()));
    };
    let sockets = netsrs::collect_sockets(false)
        .map_err(|error| format!("cannot collect sockets: {error}"))?;
    let mut diagnostics = netsrs::review::listeners::check_listeners(&sockets);
    diagnostics.extend(netsrs::review::listeners::duplicate_listener_ports(&sockets));
    render::render("listeners", &diagnostics, json_output)
}
