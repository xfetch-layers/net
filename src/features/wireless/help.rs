pub(crate) const USAGE: &str = "xfetch net wireless [--show-ssid] [--json]";

pub(crate) fn help() -> String {
    "Usage: xfetch net wireless [--show-ssid] [--json]\n\nShow local wireless link state: signal, quality, channel, tx power and counters. SSIDs are redacted by default.\n\nOptions:\n  --show-ssid    Print the SSID instead of <redacted>\n  --json         Print a JSON array\n  -h, --help\n".to_string()
}
