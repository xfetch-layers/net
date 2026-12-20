pub(crate) const USAGE: &str = "xfetch net review all [--json]";

pub(crate) fn help() -> String {
    format!("Usage: {USAGE}\n\nRun all listener, configuration and hygiene checks plus firewall/collector notes.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n")
}
