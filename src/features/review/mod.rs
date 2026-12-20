mod all;
mod config;
mod help;
mod hygiene;
mod listeners;
mod render;

use help::{USAGE, help};
use xfetch_layer_api::LayerCommand;

use crate::features::util;
use crate::features::FeatureResult;

use super::feature::Feature;

pub(crate) struct ReviewFeature;

pub(crate) static FEATURE: ReviewFeature = ReviewFeature;

impl Feature for ReviewFeature {
    fn name(&self) -> &'static str {
        "review"
    }

    fn summary(&self) -> &'static str {
        "Rule-based review of local network state"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "net review".to_string(),
            description: self.summary().to_string(),
            usage: USAGE.to_string(),
        }
    }
}

fn execute(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(first) = args.first() else {
        return all::run(&[], cwd);
    };
    if util::is_help(first) {
        return Ok(FeatureResult::ok(help()));
    }
    if first.starts_with('-') && args.iter().any(|arg| util::is_help(arg)) {
        return Ok(FeatureResult::ok(help()));
    }
    if first == "all" {
        return all::run(&args[1..], cwd);
    }
    let rest = &args[1..];
    match first.as_str() {
        "listeners" => listeners::run(rest, cwd),
        "config" => config::run(rest, cwd),
        "hygiene" => hygiene::run(rest, cwd),
        other => {
            if args.iter().any(|arg| util::is_help(arg)) {
                Ok(FeatureResult::ok(help()))
            } else {
                Err(format!("unknown review command '{other}'\n\n{}", help()))
            }
        }
    }
}
