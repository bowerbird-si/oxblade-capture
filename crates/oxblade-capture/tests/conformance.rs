//! Every conformance case that has a Rust Blade template, compared with what Laravel rendered for
//! the same template through ryangjchandler/blade-capture-directive.
//!
//! A case without `rust-expectation.json` must render PHP's bytes. One with `mode: "error"` must
//! fail in the named phase with a diagnostic that contains the given text. One with `mode:
//! "difference"` must render the given bytes, which differ from PHP's on purpose.
//!
//! One test function per case: `parity.toml` names them.

#![allow(missing_docs, clippy::unwrap_used, clippy::expect_used)]

use std::{
    fs,
    path::{Path, PathBuf},
};

use oxblade::{
    engine::Environment,
    error::{Error, ErrorKind},
    loader::{FilesystemLoader, MemoryLoader},
    value::ValueMap,
};
use serde::Deserialize;
use serde_json::Value;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance");

/// This file's own source, to see which cases have a test below.
const SOURCE: &str = include_str!("conformance.rs");

#[test]
fn every_case_with_a_rust_template_has_a_test() {
    let groups = fs::read_dir(Path::new(ROOT).join("cases")).unwrap();
    let mut missing = Vec::new();
    for group in groups {
        let group = group.unwrap().path();
        for case in fs::read_dir(&group).unwrap() {
            let case = case.unwrap().path();
            if !case.join("template.blade.html").is_file() {
                continue;
            }
            let id = format!(
                "{}/{}",
                group.file_name().unwrap().to_string_lossy(),
                case.file_name().unwrap().to_string_lossy()
            );
            if !SOURCE.contains(&format!("check(\"{id}\")")) {
                missing.push(id);
            }
        }
    }
    assert!(missing.is_empty(), "cases without a test: {missing:?}");
}

#[test]
fn arguments_default_calling_a_function() {
    check("arguments/default-calling-a-function");
}

#[test]
fn arguments_default_closure_with_parameters() {
    check("arguments/default-closure-with-parameters");
}

#[test]
fn arguments_default_value() {
    check("arguments/default-value");
}

#[test]
fn arguments_default_with_comma_in_brackets() {
    check("arguments/default-with-comma-in-brackets");
}

#[test]
fn arguments_default_with_nested_parentheses() {
    check("arguments/default-with-nested-parentheses");
}

#[test]
fn arguments_default_with_quotes_comma_and_newline() {
    check("arguments/default-with-quotes-comma-and-newline");
}

#[test]
fn arguments_defaults_of_each_type() {
    check("arguments/defaults-of-each-type");
}

#[test]
fn arguments_no_parameters() {
    check("arguments/no-parameters");
}

#[test]
fn arguments_one_parameter() {
    check("arguments/one-parameter");
}

#[test]
fn arguments_required_after_default() {
    check("arguments/required-after-default");
}

#[test]
fn arguments_trailing_comma_after_parameter() {
    check("arguments/trailing-comma-after-parameter");
}

#[test]
fn arguments_trailing_comma_without_parameters() {
    check("arguments/trailing-comma-without-parameters");
}

#[test]
fn calls_call_as_a_condition() {
    check("calls/call-as-a-condition");
}

#[test]
fn calls_call_inside_a_conditional_echo() {
    check("calls/call-inside-a-conditional-echo");
}

#[test]
fn calls_call_result_stored_in_a_variable() {
    check("calls/call-result-stored-in-a-variable");
}

#[test]
fn calls_extra_arguments_ignored() {
    check("calls/extra-arguments-ignored");
}

#[test]
fn calls_parameter_named_args() {
    check("calls/parameter-named-args");
}

#[test]
fn calls_positional_arguments_fill_defaults() {
    check("calls/positional-arguments-fill-defaults");
}

#[test]
fn calls_required_after_default_missing() {
    check("calls/required-after-default-missing");
}

#[test]
fn calls_required_after_default_none() {
    check("calls/required-after-default-none");
}

#[test]
fn calls_too_few_arguments() {
    check("calls/too-few-arguments");
}

#[test]
fn directives_closer_ignores_arguments() {
    check("directives/closer-ignores-arguments");
}

#[test]
fn directives_closer_on_next_line_after_opener() {
    check("directives/closer-on-next-line-after-opener");
}

#[test]
fn directives_closer_without_opener() {
    check("directives/closer-without-opener");
}

#[test]
fn directives_escaped_directives_stay_literal() {
    check("directives/escaped-directives-stay-literal");
}

#[test]
fn directives_no_spaces() {
    check("directives/no-spaces");
}

#[test]
fn directives_opener_without_parentheses() {
    check("directives/opener-without-parentheses");
}

#[test]
fn directives_pair_defines_a_callable() {
    check("directives/pair-defines-a-callable");
}

#[test]
fn directives_spaces_around_name_and_arguments() {
    check("directives/spaces-around-name-and-arguments");
}

#[test]
fn directives_unclosed_block() {
    check("directives/unclosed-block");
}

#[test]
fn directives_uppercase_names_stay_literal() {
    check("directives/uppercase-names-stay-literal");
}

#[test]
fn directives_uppercase_opener_breaks_the_closer() {
    check("directives/uppercase-opener-breaks-the-closer");
}

#[test]
fn directives_verbatim_keeps_the_directives() {
    check("directives/verbatim-keeps-the-directives");
}

#[test]
fn errors_called_before_definition() {
    check("errors/called-before-definition");
}

#[test]
fn errors_undefined_variable_in_a_called_body() {
    check("errors/undefined-variable-in-a-called-body");
}

#[test]
fn escaping_body_echoes_still_escape() {
    check("escaping/body-echoes-still-escape");
}

#[test]
fn escaping_call_inside_an_attribute() {
    check("escaping/call-inside-an-attribute");
}

#[test]
fn escaping_echo_without_a_call() {
    check("escaping/echo-without-a-call");
}

#[test]
fn escaping_raw_echo_without_a_call() {
    check("escaping/raw-echo-without-a-call");
}

#[test]
fn escaping_result_is_trusted_html() {
    check("escaping/result-is-trusted-html");
}

#[test]
fn nesting_adjacent_closers() {
    check("nesting/adjacent-closers");
}

#[test]
fn nesting_body_calls_another_capture() {
    check("nesting/body-calls-another-capture");
}

#[test]
fn nesting_captured_in_one_loop_called_in_another() {
    check("nesting/captured-in-one-loop-called-in-another");
}

#[test]
fn nesting_inner_capture_created_per_outer_call() {
    check("nesting/inner-capture-created-per-outer-call");
}

#[test]
fn nesting_inner_capture_stays_inside_the_outer_body() {
    check("nesting/inner-capture-stays-inside-the-outer-body");
}

#[test]
fn nesting_later_capture_is_not_in_the_snapshot() {
    check("nesting/later-capture-is-not-in-the-snapshot");
}

#[test]
fn output_block_on_one_line() {
    check("output/block-on-one-line");
}

#[test]
fn output_body_reads_a_stack() {
    check("output/body-reads-a-stack");
}

#[test]
fn output_control_flow_inside_the_body() {
    check("output/control-flow-inside-the-body");
}

#[test]
fn output_crlf_line_endings() {
    check("output/crlf-line-endings");
}

#[test]
fn output_empty_body() {
    check("output/empty-body");
}

#[test]
fn output_fragment_inside_the_body() {
    check("output/fragment-inside-the-body");
}

#[test]
fn output_include_with_section_inside_the_body() {
    check("output/include-with-section-inside-the-body");
}

#[test]
fn output_never_called_never_rendered() {
    check("output/never-called-never-rendered");
}

#[test]
fn output_once_explicit_key_shared_with_the_caller() {
    check("output/once-explicit-key-shared-with-the-caller");
}

#[test]
fn output_once_inside_the_body_runs_on_the_first_call() {
    check("output/once-inside-the-body-runs-on-the-first-call");
}

#[test]
fn output_prepend_inside_the_body() {
    check("output/prepend-inside-the-body");
}

#[test]
fn output_push_inside_the_body_runs_per_call() {
    check("output/push-inside-the-body-runs-per-call");
}

#[test]
fn output_section_inside_the_body() {
    check("output/section-inside-the-body");
}

#[test]
fn output_section_read_inside_the_body() {
    check("output/section-read-inside-the-body");
}

#[test]
fn output_whitespace_around_the_block() {
    check("output/whitespace-around-the-block");
}

#[test]
fn scope_body_assignments_stay_local() {
    check("scope/body-assignments-stay-local");
}

#[test]
fn scope_captures_the_last_loop_iteration() {
    check("scope/captures-the-last-loop-iteration");
}

#[test]
fn scope_copy_taken_at_definition() {
    check("scope/copy-taken-at-definition");
}

#[test]
fn scope_defined_in_a_child_view_visible_in_its_layout() {
    check("scope/defined-in-a-child-view-visible-in-its-layout");
}

#[test]
fn scope_defined_in_foreach_visible_after() {
    check("scope/defined-in-foreach-visible-after");
}

#[test]
fn scope_defined_in_if_visible_after() {
    check("scope/defined-in-if-visible-after");
}

#[test]
fn scope_defined_in_once_visible_after() {
    check("scope/defined-in-once-visible-after");
}

#[test]
fn scope_defined_in_section_visible_after() {
    check("scope/defined-in-section-visible-after");
}

#[test]
fn scope_each_iteration_captures_its_own_values() {
    check("scope/each-iteration-captures-its-own-values");
}

#[test]
fn scope_first_capture_cannot_call_itself() {
    check("scope/first-capture-cannot-call-itself");
}

#[test]
fn scope_inherits_variables_defined_earlier() {
    check("scope/inherits-variables-defined-earlier");
}

#[test]
fn scope_inherits_view_data() {
    check("scope/inherits-view-data");
}

#[test]
fn scope_parameter_takes_precedence() {
    check("scope/parameter-takes-precedence");
}

#[test]
fn scope_redefinition_can_call_the_previous() {
    check("scope/redefinition-can-call-the-previous");
}

#[test]
fn scope_redefinition_last_wins() {
    check("scope/redefinition-last-wins");
}

#[test]
fn scope_snapshot_shares_objects_not_arrays() {
    check("scope/snapshot-shares-objects-not-arrays");
}

#[test]
fn scope_variable_named_args_is_shadowed() {
    check("scope/variable-named-args-is-shadowed");
}

#[test]
fn scope_variables_defined_later_are_not_captured() {
    check("scope/variables-defined-later-are-not-captured");
}

#[test]
fn targets_array_index_target() {
    check("targets/array-index-target");
}

#[test]
fn targets_body_includes_a_view() {
    check("targets/body-includes-a-view");
}

#[test]
fn targets_include_definition_does_not_leak() {
    check("targets/include-definition-does-not-leak");
}

#[test]
fn targets_passed_into_an_include() {
    check("targets/passed-into-an-include");
}

#[test]
fn targets_passed_to_a_component() {
    check("targets/passed-to-a-component");
}

#[test]
fn targets_passes_implicitly_into_an_include() {
    check("targets/passes-implicitly-into-an-include");
}

#[test]
fn targets_stored_in_a_map() {
    check("targets/stored-in-a-map");
}

#[test]
fn targets_target_shadows_view_data() {
    check("targets/target-shadows-view-data");
}

/// When the port must fail: before the template runs, or while it runs.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Phase {
    /// The template does not compile.
    Compile,
    /// The template compiles and fails while it renders.
    Render,
}

/// How a case compares when not by bytes, from its `rust-expectation.json`.
#[derive(Debug, Deserialize)]
#[serde(tag = "mode", rename_all = "lowercase")]
enum Expectation {
    /// The port fails in this phase with a diagnostic that contains the text.
    Error {
        /// When it fails.
        phase: Phase,
        /// A text specific to this failure.
        contains: String,
    },
    /// The port renders these bytes, which differ from PHP's on purpose.
    Difference {
        /// The port's bytes.
        html: String,
    },
}

fn directory(id: &str) -> PathBuf {
    Path::new(ROOT).join("cases").join(id)
}

/// Renders the case's Rust Blade template, with the directive registered, over the view data
/// both templates share.
fn render(dir: &Path, template: &str) -> Result<String, Error> {
    let json = fs::read_to_string(dir.join("data.json"))
        .ok()
        .map(|text| serde_json::from_str::<Value>(&text).expect("data.json parses"));
    let data = match json.as_ref().and_then(Value::as_object) {
        Some(fields) => fields
            .iter()
            .map(|(key, value)| (key.clone(), oxblade::value::Value::Json(value)))
            .collect(),
        None => ValueMap::new(),
    };
    let views = dir.join("views");
    if views.is_dir() {
        let environment = oxblade_capture::extend(Environment::builder(FilesystemLoader::new(&views)))
            .expect("the directive registers")
            .build();
        environment.render_str(template, data)
    } else {
        let environment = oxblade_capture::extend(Environment::builder(MemoryLoader::new()))
            .expect("the directive registers")
            .build();
        environment.render_str(template, data)
    }
}

/// The bytes Laravel rendered for the case, from its group's fixture file.
fn php_html(id: &str) -> String {
    let (group, case) = id.split_once('/').unwrap();
    let fixtures: Value = serde_json::from_str(
        &fs::read_to_string(Path::new(ROOT).join("fixtures").join(format!("{group}.json"))).unwrap(),
    )
    .unwrap();
    fixtures["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["id"] == case)
        .unwrap_or_else(|| panic!("{id}: no fixture entry"))["html"]
        .as_str()
        .unwrap_or_else(|| panic!("{id}: PHP raised an error, so the case needs rust-expectation.json"))
        .to_owned()
}

fn failed_in(error: &Error) -> Phase {
    match error.kind {
        ErrorKind::Parse | ErrorKind::Compile | ErrorKind::Syntax => Phase::Compile,
        _ => Phase::Render,
    }
}

fn check(id: &str) {
    let dir = directory(id);
    let template =
        fs::read_to_string(dir.join("template.blade.html")).unwrap_or_else(|error| panic!("{id}: {error}"));
    let rendered = render(&dir, &template);
    let expectation = fs::read_to_string(dir.join("rust-expectation.json"))
        .ok()
        .map(|text| serde_json::from_str::<Expectation>(&text).expect("rust-expectation.json parses"));
    match expectation {
        None => assert_eq!(
            rendered.unwrap_or_else(|error| panic!("{id}: {error}")),
            php_html(id),
            "{id}"
        ),
        Some(Expectation::Error { phase, contains }) => {
            let error = match rendered {
                Err(error) => error,
                Ok(html) => panic!("{id}: the port rendered where it must fail: {html:?}"),
            };
            assert_eq!(failed_in(&error), phase, "{id}: {error}");
            assert!(
                error.to_string().contains(&contains),
                "{id}: `{contains}` is not in {error}"
            );
        }
        Some(Expectation::Difference { html }) => assert_eq!(
            rendered.unwrap_or_else(|error| panic!("{id}: {error}")),
            html,
            "{id}"
        ),
    }
}
