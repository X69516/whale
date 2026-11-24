use std::collections::HashSet;

use crate::{
    error::{AccessDenied, PolicyError},
    model::{Effect, PolicyDecision, PolicyRequest, PolicyRule},
};

/// Default-deny authorization engine.
///
/// Evaluation order:
/// 1. Empty or invalid resource requests are denied immediately.
/// 2. Any matching [`Effect::Deny`] rule wins over allow rules.
/// 3. Otherwise, the first matching [`Effect::Allow`] rule permits access.
/// 4. If no rule matches, access is denied by default.
#[derive(Debug, Default, Clone)]
pub struct PolicyEngine {
    rules: Vec<PolicyRule>,
    rule_ids: HashSet<String>,
}

impl PolicyEngine {
    /// Creates an empty default-deny policy engine.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a validated [`PolicyRule`], rejecting duplicate rule IDs.
    pub fn add_rule(&mut self, rule: PolicyRule) -> Result<(), PolicyError> {
        if rule.id.trim().is_empty() {
            return Err(PolicyError::EmptyRuleId);
        }
        rule.resource.validate()?;

        if !self.rule_ids.insert(rule.id.clone()) {
            return Err(PolicyError::DuplicateRuleId(rule.id));
        }

        self.rules.push(rule);
        Ok(())
    }

    /// Returns the number of configured rules.
    pub fn len(&self) -> usize {
        self.rules.len()
    }

    /// Returns `true` when no rules have been configured.
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// Evaluates `request` and returns an auditable [`PolicyDecision`].
    pub fn evaluate(&self, request: &PolicyRequest<'_>) -> PolicyDecision {
        if request.resource.trim().is_empty() {
            return PolicyDecision {
                effect: Effect::Deny,
                matched_rule: None,
                reason: "empty resource target",
            };
        }

        let mut matched_allow: Option<&PolicyRule> = None;

        for rule in &self.rules {
            if !rule.matches(request) {
                continue;
            }

            match rule.effect {
                Effect::Deny => {
                    return PolicyDecision {
                        effect: Effect::Deny,
                        matched_rule: Some(rule.id.clone()),
                        reason: "explicit deny rule matched",
                    };
                }
                Effect::Allow => {
                    if matched_allow.is_none() {
                        matched_allow = Some(rule);
                    }
                }
            }
        }

        if let Some(rule) = matched_allow {
            return PolicyDecision {
                effect: Effect::Allow,
                matched_rule: Some(rule.id.clone()),
                reason: "explicit allow rule matched",
            };
        }

        PolicyDecision {
            effect: Effect::Deny,
            matched_rule: None,
            reason: "default deny: no matching allow rule",
        }
    }

    /// Evaluates `request` and returns `Err(AccessDenied)` unless explicitly allowed.
    pub fn enforce(&self, request: &PolicyRequest<'_>) -> Result<PolicyDecision, AccessDenied> {
        let decision = self.evaluate(request);
        if decision.is_allowed() {
            Ok(decision)
        } else {
            Err(AccessDenied {
                matched_rule: decision.matched_rule,
                reason: decision.reason,
            })
        }
    }
}
