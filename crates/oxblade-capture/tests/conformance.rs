//! Every conformance case that has a Rust Blade template, compared with what Laravel rendered for
//! the same template through ryangjchandler/blade-capture-directive.
//!
//! A case without `rust-expectation.json` must render PHP's bytes. One with `mode: "error"` must
//! fail in the named phase with a diagnostic that contains the given text. One with `mode:
//! "difference"` must render the given bytes, which differ from PHP's on purpose.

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

/// Every case that has a Rust Blade template, as `group/id`.
const CASES: &[&str] = &[
    "arguments/default-calling-a-function",
    "arguments/default-closure-with-parameters",
    "arguments/default-value",
    "arguments/default-with-comma-in-brackets",
    "arguments/default-with-nested-parentheses",
    "arguments/default-with-quotes-comma-and-newline",
    "arguments/defaults-of-each-type",
    "arguments/no-parameters",
    "arguments/one-parameter",
    "arguments/required-after-default",
    "arguments/trailing-comma-after-parameter",
    "arguments/trailing-comma-without-parameters",
    "calls/call-as-a-condition",
    "calls/call-inside-a-conditional-echo",
    "calls/call-result-stored-in-a-variable",
    "calls/extra-arguments-ignored",
    "calls/parameter-named-args",
    "calls/positional-arguments-fill-defaults",
    "calls/required-after-default-missing",
    "calls/required-after-default-none",
    "calls/too-few-arguments",
    "directives/closer-ignores-arguments",
    "directives/closer-on-next-line-after-opener",
    "directives/closer-without-opener",
    "directives/escaped-directives-stay-literal",
    "directives/no-spaces",
    "directives/opener-without-parentheses",
    "directives/pair-defines-a-callable",
    "directives/spaces-around-name-and-arguments",
    "directives/unclosed-block",
    "directives/uppercase-names-stay-literal",
    "directives/uppercase-opener-breaks-the-closer",
    "directives/verbatim-keeps-the-directives",
    "errors/called-before-definition",
    "errors/undefined-variable-in-a-called-body",
    "escaping/body-echoes-still-escape",
    "escaping/call-inside-an-attribute",
    "escaping/echo-without-a-call",
    "escaping/raw-echo-without-a-call",
    "escaping/result-is-trusted-html",
    "nesting/adjacent-closers",
    "nesting/body-calls-another-capture",
    "nesting/captured-in-one-loop-called-in-another",
    "nesting/inner-capture-created-per-outer-call",
    "nesting/inner-capture-stays-inside-the-outer-body",
    "nesting/later-capture-is-not-in-the-snapshot",
    "output/block-on-one-line",
    "output/body-reads-a-stack",
    "output/control-flow-inside-the-body",
    "output/crlf-line-endings",
    "output/empty-body",
    "output/fragment-inside-the-body",
    "output/include-with-section-inside-the-body",
    "output/never-called-never-rendered",
    "output/once-explicit-key-shared-with-the-caller",
    "output/once-inside-the-body-runs-on-the-first-call",
    "output/prepend-inside-the-body",
    "output/push-inside-the-body-runs-per-call",
    "output/section-inside-the-body",
    "output/section-read-inside-the-body",
    "output/whitespace-around-the-block",
    "scope/body-assignments-stay-local",
    "scope/captures-the-last-loop-iteration",
    "scope/copy-taken-at-definition",
    "scope/defined-in-a-child-view-visible-in-its-layout",
    "scope/defined-in-foreach-visible-after",
    "scope/defined-in-if-visible-after",
    "scope/defined-in-once-visible-after",
    "scope/defined-in-section-visible-after",
    "scope/each-iteration-captures-its-own-values",
    "scope/first-capture-cannot-call-itself",
    "scope/inherits-variables-defined-earlier",
    "scope/inherits-view-data",
    "scope/parameter-takes-precedence",
    "scope/redefinition-can-call-the-previous",
    "scope/redefinition-last-wins",
    "scope/snapshot-shares-objects-not-arrays",
    "scope/variable-named-args-is-shadowed",
    "scope/variables-defined-later-are-not-captured",
    "targets/array-index-target",
    "targets/body-includes-a-view",
    "targets/include-definition-does-not-leak",
    "targets/passed-into-an-include",
    "targets/passed-to-a-component",
    "targets/passes-implicitly-into-an-include",
    "targets/stored-in-a-map",
    "targets/target-shadows-view-data",
];

/// One test per case, and one test that every case has its test.
macro_rules! case_tests {
    ($($id:literal => $name:ident),* $(,)?) => {
        $(#[test]
        fn $name() {
            check($id);
        })*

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
                    if !CASES.contains(&id.as_str()) {
                        missing.push(id);
                    }
                }
            }
            assert!(missing.is_empty(), "cases without a test: {missing:?}");
        }
    };
}

case_tests! {
    "arguments/default-calling-a-function" => arguments_default_calling_a_function,
    "arguments/default-closure-with-parameters" => arguments_default_closure_with_parameters,
    "arguments/default-value" => arguments_default_value,
    "arguments/default-with-comma-in-brackets" => arguments_default_with_comma_in_brackets,
    "arguments/default-with-nested-parentheses" => arguments_default_with_nested_parentheses,
    "arguments/default-with-quotes-comma-and-newline" => arguments_default_with_quotes_comma_and_newline,
    "arguments/defaults-of-each-type" => arguments_defaults_of_each_type,
    "arguments/no-parameters" => arguments_no_parameters,
    "arguments/one-parameter" => arguments_one_parameter,
    "arguments/required-after-default" => arguments_required_after_default,
    "arguments/trailing-comma-after-parameter" => arguments_trailing_comma_after_parameter,
    "arguments/trailing-comma-without-parameters" => arguments_trailing_comma_without_parameters,
    "calls/call-as-a-condition" => calls_call_as_a_condition,
    "calls/call-inside-a-conditional-echo" => calls_call_inside_a_conditional_echo,
    "calls/call-result-stored-in-a-variable" => calls_call_result_stored_in_a_variable,
    "calls/extra-arguments-ignored" => calls_extra_arguments_ignored,
    "calls/parameter-named-args" => calls_parameter_named_args,
    "calls/positional-arguments-fill-defaults" => calls_positional_arguments_fill_defaults,
    "calls/required-after-default-missing" => calls_required_after_default_missing,
    "calls/required-after-default-none" => calls_required_after_default_none,
    "calls/too-few-arguments" => calls_too_few_arguments,
    "directives/closer-ignores-arguments" => directives_closer_ignores_arguments,
    "directives/closer-on-next-line-after-opener" => directives_closer_on_next_line_after_opener,
    "directives/closer-without-opener" => directives_closer_without_opener,
    "directives/escaped-directives-stay-literal" => directives_escaped_directives_stay_literal,
    "directives/no-spaces" => directives_no_spaces,
    "directives/opener-without-parentheses" => directives_opener_without_parentheses,
    "directives/pair-defines-a-callable" => directives_pair_defines_a_callable,
    "directives/spaces-around-name-and-arguments" => directives_spaces_around_name_and_arguments,
    "directives/unclosed-block" => directives_unclosed_block,
    "directives/uppercase-names-stay-literal" => directives_uppercase_names_stay_literal,
    "directives/uppercase-opener-breaks-the-closer" => directives_uppercase_opener_breaks_the_closer,
    "directives/verbatim-keeps-the-directives" => directives_verbatim_keeps_the_directives,
    "errors/called-before-definition" => errors_called_before_definition,
    "errors/undefined-variable-in-a-called-body" => errors_undefined_variable_in_a_called_body,
    "escaping/body-echoes-still-escape" => escaping_body_echoes_still_escape,
    "escaping/call-inside-an-attribute" => escaping_call_inside_an_attribute,
    "escaping/echo-without-a-call" => escaping_echo_without_a_call,
    "escaping/raw-echo-without-a-call" => escaping_raw_echo_without_a_call,
    "escaping/result-is-trusted-html" => escaping_result_is_trusted_html,
    "nesting/adjacent-closers" => nesting_adjacent_closers,
    "nesting/body-calls-another-capture" => nesting_body_calls_another_capture,
    "nesting/captured-in-one-loop-called-in-another" => nesting_captured_in_one_loop_called_in_another,
    "nesting/inner-capture-created-per-outer-call" => nesting_inner_capture_created_per_outer_call,
    "nesting/inner-capture-stays-inside-the-outer-body" => nesting_inner_capture_stays_inside_the_outer_body,
    "nesting/later-capture-is-not-in-the-snapshot" => nesting_later_capture_is_not_in_the_snapshot,
    "output/block-on-one-line" => output_block_on_one_line,
    "output/body-reads-a-stack" => output_body_reads_a_stack,
    "output/control-flow-inside-the-body" => output_control_flow_inside_the_body,
    "output/crlf-line-endings" => output_crlf_line_endings,
    "output/empty-body" => output_empty_body,
    "output/fragment-inside-the-body" => output_fragment_inside_the_body,
    "output/include-with-section-inside-the-body" => output_include_with_section_inside_the_body,
    "output/never-called-never-rendered" => output_never_called_never_rendered,
    "output/once-explicit-key-shared-with-the-caller" => output_once_explicit_key_shared_with_the_caller,
    "output/once-inside-the-body-runs-on-the-first-call" => output_once_inside_the_body_runs_on_the_first_call,
    "output/prepend-inside-the-body" => output_prepend_inside_the_body,
    "output/push-inside-the-body-runs-per-call" => output_push_inside_the_body_runs_per_call,
    "output/section-inside-the-body" => output_section_inside_the_body,
    "output/section-read-inside-the-body" => output_section_read_inside_the_body,
    "output/whitespace-around-the-block" => output_whitespace_around_the_block,
    "scope/body-assignments-stay-local" => scope_body_assignments_stay_local,
    "scope/captures-the-last-loop-iteration" => scope_captures_the_last_loop_iteration,
    "scope/copy-taken-at-definition" => scope_copy_taken_at_definition,
    "scope/defined-in-a-child-view-visible-in-its-layout" => scope_defined_in_a_child_view_visible_in_its_layout,
    "scope/defined-in-foreach-visible-after" => scope_defined_in_foreach_visible_after,
    "scope/defined-in-if-visible-after" => scope_defined_in_if_visible_after,
    "scope/defined-in-once-visible-after" => scope_defined_in_once_visible_after,
    "scope/defined-in-section-visible-after" => scope_defined_in_section_visible_after,
    "scope/each-iteration-captures-its-own-values" => scope_each_iteration_captures_its_own_values,
    "scope/first-capture-cannot-call-itself" => scope_first_capture_cannot_call_itself,
    "scope/inherits-variables-defined-earlier" => scope_inherits_variables_defined_earlier,
    "scope/inherits-view-data" => scope_inherits_view_data,
    "scope/parameter-takes-precedence" => scope_parameter_takes_precedence,
    "scope/redefinition-can-call-the-previous" => scope_redefinition_can_call_the_previous,
    "scope/redefinition-last-wins" => scope_redefinition_last_wins,
    "scope/snapshot-shares-objects-not-arrays" => scope_snapshot_shares_objects_not_arrays,
    "scope/variable-named-args-is-shadowed" => scope_variable_named_args_is_shadowed,
    "scope/variables-defined-later-are-not-captured" => scope_variables_defined_later_are_not_captured,
    "targets/array-index-target" => targets_array_index_target,
    "targets/body-includes-a-view" => targets_body_includes_a_view,
    "targets/include-definition-does-not-leak" => targets_include_definition_does_not_leak,
    "targets/passed-into-an-include" => targets_passed_into_an_include,
    "targets/passed-to-a-component" => targets_passed_to_a_component,
    "targets/passes-implicitly-into-an-include" => targets_passes_implicitly_into_an_include,
    "targets/stored-in-a-map" => targets_stored_in_a_map,
    "targets/target-shadows-view-data" => targets_target_shadows_view_data,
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
