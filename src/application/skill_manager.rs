use crate::domain::content::ContentBlock;
use crate::domain::error::AgentError;
use crate::domain::error::AgentErrorCode;
use crate::domain::skill::SkillDefinition;
use std::collections::HashMap;
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedSkillUse {
    pub invoked_skill_names: Vec<String>,
    pub injected_prompts: Vec<String>,
}

pub struct SkillManager;

impl SkillManager {
    pub fn resolve(
        user_input: &[ContentBlock],
        skills: &HashMap<String, SkillDefinition>,
    ) -> Result<ResolvedSkillUse, AgentError> {
        let mut seen = HashSet::new();
        let mut invoked_skill_names = Vec::new();
        let mut injected_prompts = Vec::new();

        // 只扫描顶层 text block，避免把文件正文里的 `/commit` 之类误判成显式 skill 调用。
        for block in user_input {
            let Some(text) = block.explicit_text() else {
                continue;
            };
            for token in text.split_whitespace() {
                let Some(skill_name) = token.strip_prefix('/') else {
                    continue;
                };
                if skill_name.is_empty() || !seen.insert(skill_name.to_string()) {
                    continue;
                }
                let skill = skills.get(skill_name).ok_or_else(|| {
                    AgentError::new(
                        AgentErrorCode::SkillNotFound,
                        format!("skill `{skill_name}` is not registered"),
                    )
                })?;
                invoked_skill_names.push(skill.name.clone());
                injected_prompts.push(format!(
                    "<skill name=\"{}\">\n{}\n</skill>",
                    skill.name, skill.prompt
                ));
            }
        }

        Ok(ResolvedSkillUse {
            invoked_skill_names,
            injected_prompts,
        })
    }
}
