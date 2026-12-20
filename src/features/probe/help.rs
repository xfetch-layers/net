pub(crate) const USAGE: &str = "xfetch net probe <host> [--tcp PORT] [--timeout-ms N] [--json]";

pub(crate) fn help() -> String {
    "Usage: xfetch net probe <host> [--tcp PORT] [--timeout-ms N] [--json]\n\nResolve a host and, with --tcp, attempt a bounded TCP connection to each resolved address. This command is an explicit active network probe.\n\nOptions:\n  --tcp <port>         Attempt a TCP connection to this port\n  --timeout-ms <N>     Per-attempt timeout between 1 and 60000 ms (default 2000)\n  --json               Print a JSON object\n  -h, --help\n".to_string()
}
