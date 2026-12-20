pub(crate) const USAGE: &str = "xfetch net review hygiene [--json]";

pub(crate) fn help() -> String {
    format!("Usage: {USAGE}\n\nReview neighbor cache conflicts, duplicate IP/MAC mappings and failed neighbors.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n")
}
