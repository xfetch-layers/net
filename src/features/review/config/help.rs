pub(crate) const USAGE: &str = "xfetch net review config [--json]";

pub(crate) fn help() -> String {
    format!("Usage: {USAGE}\n\nReview route defaults, DNS resolvers, interface addresses and promiscuous flags.\n\nOptions:\n  --json    Print a JSON object\n  -h, --help\n")
}
