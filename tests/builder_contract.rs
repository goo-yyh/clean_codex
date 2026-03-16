mod common;

use claude_codex::AgentBuilder;
use claude_codex::AgentConfig;
use claude_codex::AgentErrorCode;
use claude_codex::SkillDefinition;
use common::RecordingTool;
use common::TestProvider;

fn base_config() -> AgentConfig {
    AgentConfig {
        default_model: "gpt-test".to_string(),
        memory_namespace: "workspace".to_string(),
        ..AgentConfig::default()
    }
}

#[test]
fn rejects_invalid_default_model() {
    let result = AgentBuilder::new(base_config())
        .register_model_provider(TestProvider::new("provider", "gpt-other", [], vec![]))
        .build();

    let error = match result {
        Ok(_) => panic!("build should fail"),
        Err(error) => error,
    };
    assert_eq!(error.code, AgentErrorCode::InvalidDefaultModel);
}

#[test]
fn rejects_duplicate_tool_name() {
    let result = AgentBuilder::new(base_config())
        .register_model_provider(TestProvider::new("provider", "gpt-test", [], vec![]))
        .register_tool_handler(RecordingTool::new("echo", false))
        .register_tool_handler(RecordingTool::new("echo", false))
        .build();

    let error = match result {
        Ok(_) => panic!("build should fail"),
        Err(error) => error,
    };
    assert_eq!(error.code, AgentErrorCode::NameConflict);
}

#[test]
fn rejects_skill_missing_tool_dependency() {
    let result = AgentBuilder::new(base_config())
        .register_model_provider(TestProvider::new("provider", "gpt-test", [], vec![]))
        .register_skill(SkillDefinition {
            name: "commit".to_string(),
            display_name: "Commit".to_string(),
            description: "Create a git commit".to_string(),
            prompt: "Commit the change".to_string(),
            tool_dependencies: vec!["git".to_string()],
            allow_implicit_invocation: true,
        })
        .build();

    let error = match result {
        Ok(_) => panic!("build should fail"),
        Err(error) => error,
    };
    assert_eq!(error.code, AgentErrorCode::SkillDependencyNotMet);
}
