mod common;

use claude_codex::AgentBuilder;
use claude_codex::AgentConfig;
use claude_codex::SessionListQuery;
use claude_codex::SessionStorage;
use claude_codex::domain::ledger::SESSION_PROFILE_KEY;
use claude_codex::domain::ledger::SessionEventPayload;
use claude_codex::support::in_memory::InMemorySessionStorage;
use common::AbortSessionStartPlugin;
use common::TestProvider;

fn base_config() -> AgentConfig {
    AgentConfig {
        default_model: "gpt-test".to_string(),
        memory_namespace: "workspace".to_string(),
        ..AgentConfig::default()
    }
}

#[tokio::test]
async fn new_session_writes_session_profile_first() {
    let provider = TestProvider::new("provider", "gpt-test", [], vec![]);
    let storage = InMemorySessionStorage::default();
    let agent = AgentBuilder::new(base_config())
        .register_model_provider(provider)
        .register_session_storage(storage.clone())
        .build()
        .expect("agent should build");

    let session = agent
        .new_session(Default::default())
        .await
        .expect("session should be created");
    let events = storage
        .load_events(session.session_id())
        .await
        .expect("events should be persisted");

    assert!(matches!(
        &events[0].payload,
        SessionEventPayload::Metadata { key, .. } if key == SESSION_PROFILE_KEY
    ));
    session.close().await.expect("close should succeed");
}

#[tokio::test]
async fn session_busy_when_active_session_exists() {
    let provider = TestProvider::new("provider", "gpt-test", [], vec![]);
    let agent = AgentBuilder::new(base_config())
        .register_model_provider(provider)
        .build()
        .expect("agent should build");

    let session = agent
        .new_session(Default::default())
        .await
        .expect("first session should be created");
    let second = agent.new_session(Default::default()).await;

    assert!(second.is_err(), "second session should be rejected");
    session.close().await.expect("close should succeed");
}

#[tokio::test]
async fn session_start_abort_does_not_persist_half_created_session() {
    let provider = TestProvider::new("provider", "gpt-test", [], vec![]);
    let storage = InMemorySessionStorage::default();
    let agent = AgentBuilder::new(base_config())
        .register_model_provider(provider)
        .register_session_storage(storage.clone())
        .register_plugin(AbortSessionStartPlugin::new(), serde_json::Value::Null)
        .build()
        .expect("agent should build");

    let result = agent.new_session(Default::default()).await;
    assert!(result.is_err(), "session creation should be aborted");

    let page = storage
        .list_sessions(SessionListQuery {
            cursor: None,
            limit: 10,
        })
        .await
        .expect("list should succeed");
    assert!(page.items.is_empty(), "aborted session should not persist");
}
