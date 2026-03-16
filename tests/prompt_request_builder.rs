use claude_codex::AgentConfig;
use claude_codex::ContentBlock;
use claude_codex::RequestContext;
use claude_codex::ResolvedSessionConfig;
use claude_codex::SessionPinnedConfig;
use claude_codex::SkillDefinition;
use claude_codex::application::prompt_builder::PromptBuilder;
use claude_codex::application::request_builder::ChatRequestBuilder;
use claude_codex::application::request_builder::RequestBuildOptions;
use claude_codex::domain::config::SessionRuntimePolicy;
use claude_codex::domain::content::Message;
use claude_codex::domain::error::AgentErrorCode;
use claude_codex::domain::model::ModelInfo;
use claude_codex::domain::plugin::PluginDescriptor;
use claude_codex::domain::tool::ToolDescriptor;
use std::collections::BTreeSet;
use std::collections::HashMap;

fn resolved_config() -> ResolvedSessionConfig {
    ResolvedSessionConfig {
        pinned: SessionPinnedConfig {
            model_id: "gpt-test".to_string(),
            system_prompt_override: None,
            memory_namespace: "workspace".to_string(),
        },
        runtime_policy: SessionRuntimePolicy {
            tool_timeout_ms: 120_000,
            compact_threshold: 0.8,
            compact_model_id: "gpt-test".to_string(),
            compact_prompt: "compact".to_string(),
            max_tool_calls_per_turn: 50,
            memory_model_id: "gpt-test".to_string(),
            memory_checkpoint_interval: 10,
            memory_max_items: 20,
        },
    }
}

#[test]
fn skill_list_only_contains_allow_implicit_invocation() {
    let mut skills = HashMap::new();
    skills.insert(
        "commit".to_string(),
        SkillDefinition {
            name: "commit".to_string(),
            display_name: "Commit".to_string(),
            description: "Commit staged changes".to_string(),
            prompt: "Commit".to_string(),
            tool_dependencies: vec![],
            allow_implicit_invocation: true,
        },
    );
    skills.insert(
        "secret".to_string(),
        SkillDefinition {
            name: "secret".to_string(),
            display_name: "Secret".to_string(),
            description: "Hidden".to_string(),
            prompt: "Hidden".to_string(),
            tool_dependencies: vec![],
            allow_implicit_invocation: false,
        },
    );

    let prompt = PromptBuilder::render(
        &AgentConfig::default(),
        &resolved_config(),
        &skills,
        &[PluginDescriptor {
            id: "plugin".to_string(),
            display_name: "Plugin".to_string(),
            description: "Does something".to_string(),
            tapped_hooks: vec![],
        }],
        &[],
        &[],
    );

    assert!(prompt.system_prompt.contains("/commit"));
    assert!(!prompt.system_prompt.contains("/secret"));
}

#[test]
fn image_requires_vision_capability() {
    let result = ChatRequestBuilder::build(
        &claude_codex::application::prompt_builder::RenderedPrompt {
            system_prompt: "system".to_string(),
        },
        &RequestContext {
            messages: vec![Message::user(vec![ContentBlock::Image {
                mime_type: "image/png".to_string(),
                data_base64: "abc".to_string(),
            }])],
        },
        &[],
        RequestBuildOptions { allow_tools: true },
        &ModelInfo {
            model_id: "gpt-test".to_string(),
            display_name: "Test".to_string(),
            context_window: 32_000,
            capabilities: BTreeSet::new(),
        },
    );

    assert_eq!(
        result.expect_err("vision should be rejected").code,
        AgentErrorCode::ModelNotSupported
    );
}

#[test]
fn tool_definitions_only_exist_in_request_tools_and_file_content_stays_text_only() {
    let request = ChatRequestBuilder::build(
        &claude_codex::application::prompt_builder::RenderedPrompt {
            system_prompt: "system".to_string(),
        },
        &RequestContext {
            messages: vec![Message::user(vec![ContentBlock::FileContent {
                name: "notes.md".to_string(),
                mime_type: "text/markdown".to_string(),
                text: "hello".to_string(),
            }])],
        },
        &[ToolDescriptor {
            name: "echo".to_string(),
            description: "Echo".to_string(),
            parameters_schema: serde_json::json!({ "type": "object" }),
            mutating: false,
        }],
        RequestBuildOptions { allow_tools: true },
        &ModelInfo {
            model_id: "gpt-test".to_string(),
            display_name: "Test".to_string(),
            context_window: 32_000,
            capabilities: [claude_codex::ProviderCapability::ToolUse]
                .into_iter()
                .collect(),
        },
    )
    .expect("request should build");

    assert_eq!(request.tools.len(), 1);
    assert!(matches!(
        &request.messages[0].content[0],
        ContentBlock::FileContent { text, .. } if text == "hello"
    ));
}
