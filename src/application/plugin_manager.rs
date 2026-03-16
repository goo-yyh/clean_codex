use crate::application::hook_registry::HookRegistry;
use crate::application::hook_registry::PluginEntry;
use crate::domain::error::AgentError;
use crate::domain::hook::AfterToolUsePayload;
use crate::domain::hook::TurnEndPayload;
use crate::domain::plugin::PluginDescriptor;

#[derive(Clone, Default)]
pub struct PluginManager {
    registry: HookRegistry,
}

impl PluginManager {
    pub fn new(entries: Vec<PluginEntry>) -> Self {
        Self {
            registry: HookRegistry::new(entries),
        }
    }

    pub fn descriptors(&self) -> Vec<PluginDescriptor> {
        self.registry.descriptors()
    }

    pub async fn on_session_start(
        &self,
        session_id: &str,
        model_id: &str,
    ) -> Result<(), AgentError> {
        self.registry.on_session_start(session_id, model_id).await
    }

    pub async fn on_session_end(
        &self,
        session_id: &str,
        message_count: u64,
    ) -> Result<(), AgentError> {
        self.registry
            .on_session_end(session_id, message_count)
            .await
    }

    pub async fn on_turn_start(
        &self,
        session_id: &str,
        turn_id: &str,
        user_input: &[crate::domain::content::ContentBlock],
    ) -> Result<Vec<String>, AgentError> {
        self.registry
            .on_turn_start(session_id, turn_id, user_input)
            .await
    }

    pub async fn on_turn_end(&self, payload: TurnEndPayload) -> Result<(), AgentError> {
        self.registry.on_turn_end(payload).await
    }

    pub async fn on_before_tool_use(
        &self,
        session_id: &str,
        turn_id: &str,
        tool_name: &str,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, AgentError> {
        self.registry
            .on_before_tool_use(session_id, turn_id, tool_name, arguments)
            .await
    }

    pub async fn on_after_tool_use(&self, payload: AfterToolUsePayload) -> Result<(), AgentError> {
        self.registry.on_after_tool_use(payload).await
    }

    pub fn shutdown_all(&self) -> Result<(), AgentError> {
        self.registry.shutdown_all()
    }
}
