pub const DEFAULT_COMPACT_PROMPT: &str =
    "Summarize the earlier conversation faithfully and keep tool outcomes intact.";

pub const COMPACTION_SUMMARY_PREFIX: &str = "[compacted history summary]";

pub fn render_tool_limit_reached(limit: usize) -> String {
    format!(
        "[TOOL_LIMIT_REACHED] You have reached the maximum number of tool calls ({limit}) for this turn. You MUST NOT call any more tools. Summarize your progress and provide a final response."
    )
}
