pub(crate) const USAGE: &str = "xfetch net traffic [--sample-ms N] [--json]";

pub(crate) fn help() -> String {
    "Usage: xfetch net traffic [--sample-ms N] [--json]\n\nShow per-interface traffic counters. With --sample-ms, take two samples and compute per-second rates.\n\nOptions:\n  --sample-ms <N>    Sampling window between 100 and 10000 ms\n  --json             Print a JSON array\n  -h, --help\n".to_string()
}
