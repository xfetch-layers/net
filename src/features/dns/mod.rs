mod help;
mod hosts;
mod query;
mod resolvers;

use help::{USAGE, help};
use xfetch_layer_api::LayerCommand;

use crate::features::util;
use crate::features::FeatureResult;

use super::feature::Feature;

pub(crate) struct DnsFeature;

pub(crate) static FEATURE: DnsFeature = DnsFeature;

impl Feature for DnsFeature {
    fn name(&self) -> &'static str {
        "dns"
    }

    fn summary(&self) -> &'static str {
        "Resolvers, hosts overrides and DNS queries"
    }

    fn run(&self, args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
        execute(args, cwd)
    }

    fn describe(&self) -> LayerCommand {
        LayerCommand {
            name: "net dns".to_string(),
            description: self.summary().to_string(),
            usage: USAGE.to_string(),
        }
    }
}

fn execute(args: &[String], cwd: Option<&str>) -> Result<FeatureResult, String> {
    let Some(first) = args.first() else {
        return resolvers::run(&[], cwd);
    };
    if util::is_help(first) {
        return Ok(FeatureResult::ok(help()));
    }
    if first.starts_with('-') && args.iter().any(|arg| util::is_help(arg)) {
        return Ok(FeatureResult::ok(help()));
    }
    let rest = &args[1..];
    match first.as_str() {
        "resolvers" => resolvers::run(rest, cwd),
        "hosts" => hosts::run(rest, cwd),
        "query" => query::run(rest, cwd),
        other => {
            if args.iter().any(|arg| util::is_help(arg)) {
                Ok(FeatureResult::ok(help()))
            } else {
                Err(format!("unknown dns command '{other}'\n\n{}", help()))
            }
        }
    }
}
