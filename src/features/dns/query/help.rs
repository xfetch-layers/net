pub(crate) const USAGE: &str = "xfetch net dns query <name> [--type A|AAAA|CNAME|MX|NS|PTR|TXT] [--timeout-ms N] [--json]";

pub(crate) fn help() -> String {
    format!("Usage: {USAGE}\n\nRun one explicit DNS query against the first configured resolver.\n\nOptions:\n  --type <record>      Record type (default A)\n  --timeout-ms <N>     Query timeout between 1 and 60000 ms (default 2000)\n  --json               Print a JSON object\n  -h, --help\n")
}
