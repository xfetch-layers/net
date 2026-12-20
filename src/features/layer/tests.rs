use xfetch_layer_api::{LayerOperation, LayerRequest};

use crate::features::FeatureResult;

use super::*;

fn run(parts: &[&str]) -> Result<FeatureResult, String> {
    let (name, args) = parts.split_first().expect("command");
    let feature = registry::find(name).expect("feature");
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_string()).collect();
    feature.run(&args, None)
}

fn run_help(parts: &[&str]) -> FeatureResult {
    let result = run(parts).expect("help result");
    assert_eq!(result.exit_code, 0, "{parts:?}: {}", result.stdout);
    result
}

#[test]
fn top_level_help_lists_every_feature() {
    let output = help();
    for feature in registry::features() {
        assert!(output.contains(feature.name()), "{}", feature.name());
        assert!(output.contains(feature.summary()), "{}", feature.name());
    }
    assert!(output.contains("Usage: xfetch net"));
    assert!(output.contains("-h, --help"));
}

#[test]
fn feature_help_is_isolated() {
    let cases: &[(&[&str], &str)] = &[
        (&["summary"], "Usage: xfetch net summary"),
        (&["interfaces"], "Usage: xfetch net interfaces"),
        (&["routes"], "Usage: xfetch net routes"),
        (&["neighbors"], "Usage: xfetch net neighbors"),
        (&["ports"], "Usage: xfetch net ports"),
        (&["dns"], "Usage: xfetch net dns"),
        (&["dns", "resolvers"], "Usage: xfetch net dns resolvers"),
        (&["dns", "hosts"], "Usage: xfetch net dns hosts"),
        (&["dns", "query"], "Usage: xfetch net dns query"),
        (&["traffic"], "Usage: xfetch net traffic"),
        (&["firewall"], "Usage: xfetch net firewall"),
        (&["wireless"], "Usage: xfetch net wireless"),
        (&["review"], "Usage: xfetch net review"),
        (
            &["review", "listeners"],
            "Usage: xfetch net review listeners",
        ),
        (&["review", "config"], "Usage: xfetch net review config"),
        (&["review", "hygiene"], "Usage: xfetch net review hygiene"),
        (&["review", "all"], "Usage: xfetch net review all"),
        (&["probe"], "Usage: xfetch net probe"),
        (&["report"], "Usage: xfetch net report"),
    ];
    for (parts, expected) in cases {
        let mut args = parts.to_vec();
        args.push("--help");
        let result = run_help(&args);
        assert!(
            result.stdout.contains(expected),
            "{parts:?}: {}",
            result.stdout
        );
    }
}

#[test]
fn unknown_arguments_are_rejected() {
    for parts in [
        vec!["summary", "--bad"],
        vec!["interfaces", "--bad"],
        vec!["routes", "--family", "ipv9"],
        vec!["neighbors", "--bad"],
        vec!["ports", "--bad"],
        vec!["traffic", "--sample-ms", "10"],
        vec!["firewall", "--bad"],
        vec!["wireless", "--bad"],
        vec!["probe"],
        vec!["probe", "example.com", "--bad"],
        vec!["report", "--bad"],
        vec!["dns", "bogus"],
        vec!["dns", "query"],
        vec!["dns", "query", "example.com", "--type", "BAD"],
        vec!["review", "bogus"],
    ] {
        assert!(run(&parts).is_err(), "{parts:?}");
    }
}

#[test]
fn describe_lists_features_and_hook() {
    let description = build_description();
    assert_eq!(description.name, "net");
    assert!(description.hooks.contains(&"post_render".to_string()));
    assert_eq!(description.commands.len(), registry::features().len());
}

#[test]
fn post_render_appends_network_line() {
    let mut request = LayerRequest::hook(
        "net",
        LayerOperation::PostRender,
        None,
        None,
        Some(vec!["existing".to_string()]),
    );
    request.cwd = None;
    let response = apply_post_render(&request);
    let lines = response.lines.expect("lines");
    assert_eq!(lines[0], "existing");
    assert!(lines[1].starts_with("net: "), "{lines:?}");
}
