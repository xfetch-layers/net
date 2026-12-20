use netsrs::model::Diagnostic;

use crate::features::util::json;
use crate::features::{FeatureResult, to_json};

pub(crate) fn render(
    scope: &str,
    diagnostics: &[Diagnostic],
    json_output: bool,
) -> Result<FeatureResult, String> {
    let stdout = if json_output {
        to_json(&serde_json::json!({
            "scope": scope,
            "count": diagnostics.len(),
            "diagnostics": json::diagnostics(diagnostics),
        }))?
    } else if diagnostics.is_empty() {
        "no findings\n".to_string()
    } else {
        diagnostics
            .iter()
            .map(|item| {
                let mut line = format!(
                    "{} [{}] {}",
                    item.code,
                    item.severity.as_str(),
                    item.message
                );
                if let Some(target) = &item.target {
                    line.push_str(&format!(" ({target})"));
                }
                line
            })
            .collect::<Vec<_>>()
            .join("\n")
            + "\n"
    };
    if diagnostics.is_empty() {
        Ok(FeatureResult::ok(stdout))
    } else {
        Ok(FeatureResult::invalid(stdout))
    }
}
