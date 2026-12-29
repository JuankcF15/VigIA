use serde::{Deserialize, Serialize};
use serde_json::Value;

fn default_inclusion_status() -> String {
    "included".to_owned()
}

/// A process included in a versioned evaluation population.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PopulationMember {
    pub process_id: String,
    #[serde(default = "default_inclusion_status")]
    pub inclusion_status: String,
    #[serde(default)]
    pub modality_raw: Option<String>,
    #[serde(default, alias = "modality_group")]
    pub modality_normalized: Option<String>,
    #[serde(default, alias = "contract_subtype")]
    pub subtype: Option<String>,
    #[serde(default)]
    pub contract_type: Option<String>,
    #[serde(default)]
    pub entity: Option<String>,
    #[serde(default)]
    pub nit_entity: Option<String>,
    #[serde(default, alias = "status")]
    pub status: Option<String>,
    #[serde(default)]
    pub phase: Option<String>,
    #[serde(default)]
    pub adjudicated: Option<String>,
    #[serde(default)]
    pub publication_date: Option<String>,
    #[serde(default)]
    pub metadata: Value,
}

/// Versioned set of processes used as the scope of an evaluation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EvaluationPopulation {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub criteria: Value,
    #[serde(default)]
    pub population_definition: Option<Value>,
    #[serde(default)]
    pub summary: Option<Value>,
    #[serde(default)]
    pub valid_from: Option<String>,
    #[serde(default)]
    pub valid_to: Option<String>,
    #[serde(default)]
    pub metadata: Value,
    pub members: Vec<PopulationMember>,
}

impl EvaluationPopulation {
    pub fn effective_criteria(&self) -> Value {
        if !self.criteria.is_null() {
            return self.criteria.clone();
        }

        serde_json::json!({
            "population_definition": self.population_definition,
            "summary": self.summary,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{EvaluationPopulation, PopulationMember};
    use serde_json::json;

    #[test]
    fn uses_business_defaults_when_population_member_is_deserialized() {
        let member: PopulationMember = serde_json::from_value(json!({
            "process_id": "PROC-1"
        }))
        .expect("population member should deserialize");

        assert_eq!(member.inclusion_status, "included");
        assert!(member.metadata.is_null());
    }

    #[test]
    fn derives_criteria_from_population_definition_when_criteria_is_absent() {
        let population = EvaluationPopulation {
            name: "test".to_owned(),
            version: "v1".to_owned(),
            description: None,
            criteria: serde_json::Value::Null,
            population_definition: Some(json!({"year": 2025})),
            summary: Some(json!({"count": 1})),
            valid_from: None,
            valid_to: None,
            metadata: serde_json::Value::Null,
            members: Vec::new(),
        };

        assert_eq!(
            population.effective_criteria(),
            json!({
                "population_definition": {"year": 2025},
                "summary": {"count": 1}
            })
        );
    }
}
