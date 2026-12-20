pub(crate) const USAGE: &str = "xfetch net report [--show-ssid] [--json]";

pub(crate) fn help() -> String {
    "Usage: xfetch net report [--show-ssid] [--json]\n\nBuild a versioned local network snapshot report. Use --json for the complete schema.\n\nOptions:\n  --show-ssid    Print Wi-Fi SSIDs instead of <redacted>\n  --json         Print the full JSON report with schema_version\n  -h, --help\n".to_string()
}
