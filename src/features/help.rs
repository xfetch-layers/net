use super::registry;

pub(crate) const DESCRIPTION: &str = "Local network monitoring toolkit for xfetch";

pub(crate) fn help() -> String {
    let features = registry::features();
    let names = features
        .iter()
        .map(|feature| feature.name())
        .collect::<Vec<_>>()
        .join("|");
    let mut output = format!(
        "Usage: xfetch net <{names}>\n\n{DESCRIPTION}.\n\nOptions:\n  -h, --help    Show this help\n\nFeatures:\n"
    );
    for feature in features {
        output.push_str(&format!("  {:<10} {}\n", feature.name(), feature.summary()));
    }
    output.push_str("\nRun 'xfetch net <feature> --help' for feature options.\n");
    output
}
