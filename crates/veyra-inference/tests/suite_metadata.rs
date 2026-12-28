//! Mock-independent contract-suite metadata checks.

use std::collections::BTreeSet;

use veyra_core::inference::InferenceEvent;
use veyra_inference::{
    ContractCase, ContractFixture, ContractScenario, scenario_script, stream_error_expected,
};

#[test]
fn contract_case_catalog_and_names_are_stable() {
    assert_eq!(ContractCase::ALL.len(), 22);
    let mut names = BTreeSet::new();
    for case in ContractCase::ALL {
        assert!(
            names.insert(case.name()),
            "duplicate case name {}",
            case.name()
        );
    }
    assert!(names.contains("descriptor"));
    assert!(names.contains("r5_stream_error"));
    assert!(names.contains("r6_tool_call_replay"));
}

#[test]
fn all_canonical_scenarios_end_with_one_terminal_event() {
    let scenarios = [
        ContractScenario::TextWithUsage,
        ContractScenario::Reasoning,
        ContractScenario::ToolCallValid,
        ContractScenario::NoUsage,
        ContractScenario::MidStreamCancellation,
        ContractScenario::MalformedToolCall,
        ContractScenario::StreamError,
    ];
    for scenario in scenarios {
        let events = scenario_script(scenario);
        assert!(!events.is_empty(), "scenario {}", scenario.name());
        let terminal_count = events
            .iter()
            .filter(|event| {
                matches!(
                    event,
                    InferenceEvent::Finished { .. } | InferenceEvent::Error { .. }
                )
            })
            .count();
        assert_eq!(terminal_count, 1, "scenario {}", scenario.name());
        assert!(
            matches!(
                events.last(),
                Some(InferenceEvent::Finished { .. } | InferenceEvent::Error { .. })
            ),
            "scenario {}",
            scenario.name()
        );
    }
    assert_eq!(stream_error_expected().code(), "runtime_unavailable");
    assert!(stream_error_expected().retryable());
}

#[test]
fn standard_fixture_defaults_to_cooperative_event_budget()
-> Result<(), veyra_core::error::VeyraError> {
    let fixture = ContractFixture::standard()?;
    assert_eq!(fixture.max_stream_events, 1024);
    assert!(fixture.expected_descriptor.is_none());
    Ok(())
}
