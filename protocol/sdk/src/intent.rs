use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConstraintType {
    ToolBlacklist,
    ContentKeywordBlacklist,
    FrequencyLimit,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntentConstraint {
    pub intent_id: String,
    pub natural_language: String,
    pub constraint_type: ConstraintType,
    pub tool_scope: Vec<String>,
    pub blacklisted_tools: Vec<String>,
    pub blacklisted_keywords: Vec<String>,
    pub frequency_limit: Option<u32>,
    pub time_window_seconds: Option<u64>,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViolationReport {
    pub intent_id: String,
    pub operation_id: String,
    pub violated: bool,
    pub reason: Option<String>,
}

fn tool_in_scope(constraint: &IntentConstraint, tool_name: &str) -> bool {
    constraint.tool_scope.is_empty() || constraint.tool_scope.iter().any(|tool| tool == tool_name)
}

fn base_report(constraint: &IntentConstraint, violated: bool, reason: Option<String>) -> ViolationReport {
    ViolationReport {
        intent_id: constraint.intent_id.clone(),
        operation_id: String::new(),
        violated,
        reason,
    }
}

pub fn check_tool_blacklist(constraint: &IntentConstraint, tool_name: &str) -> ViolationReport {
    if !matches!(constraint.constraint_type, ConstraintType::ToolBlacklist) {
        return base_report(constraint, false, None);
    }

    if !tool_in_scope(constraint, tool_name) {
        return base_report(constraint, false, None);
    }

    if constraint
        .blacklisted_tools
        .iter()
        .any(|blocked_tool| blocked_tool == tool_name)
    {
        return base_report(
            constraint,
            true,
            Some(format!("tool '{tool_name}' is blacklisted")),
        );
    }

    base_report(constraint, false, None)
}

pub fn check_content_keywords(constraint: &IntentConstraint, content: &str) -> ViolationReport {
    if !matches!(
        constraint.constraint_type,
        ConstraintType::ContentKeywordBlacklist
    ) {
        return base_report(constraint, false, None);
    }

    let normalized_content = content.to_lowercase();

    for keyword in &constraint.blacklisted_keywords {
        if normalized_content.contains(&keyword.to_lowercase()) {
            return base_report(
                constraint,
                true,
                Some(format!("content matched blacklisted keyword '{keyword}'")),
            );
        }
    }

    base_report(constraint, false, None)
}

pub fn check_intent(
    constraint: &IntentConstraint,
    tool_name: &str,
    content: &str,
    operation_id: &str,
) -> ViolationReport {
    let mut report = match constraint.constraint_type {
        ConstraintType::ToolBlacklist => check_tool_blacklist(constraint, tool_name),
        ConstraintType::ContentKeywordBlacklist => {
            if tool_in_scope(constraint, tool_name) {
                check_content_keywords(constraint, content)
            } else {
                base_report(constraint, false, None)
            }
        }
        ConstraintType::FrequencyLimit => {
            if tool_in_scope(constraint, tool_name) {
                base_report(
                    constraint,
                    false,
                    Some("frequency check requires historical data".to_string()),
                )
            } else {
                base_report(constraint, false, None)
            }
        }
    };

    report.operation_id = operation_id.to_string();
    report
}

pub fn check_all_intents(
    constraints: &[IntentConstraint],
    tool_name: &str,
    content: &str,
    operation_id: &str,
) -> Vec<ViolationReport> {
    constraints
        .iter()
        .filter(|constraint| constraint.is_active)
        .map(|constraint| check_intent(constraint, tool_name, content, operation_id))
        .collect()
}
