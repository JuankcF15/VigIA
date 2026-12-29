use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsPackage {
    pub uri: String,
    pub version: String,
    #[serde(rename = "publishedDate")]
    pub published_date: String,
    pub publisher: OcdsPublisher,
    pub license: String,
    pub extensions: Vec<String>,
    pub releases: Vec<OcdsRelease>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsPublisher {
    pub name: String,
    pub uri: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsRelease {
    pub ocid: String,
    pub id: String,
    pub date: String,
    pub tag: Vec<String>,
    #[serde(rename = "initiationType")]
    pub initiation_type: String,
    pub language: String,
    pub parties: Vec<OcdsParty>,
    pub buyer: OcdsBuyer,
    pub tender: OcdsTender,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub planning: Option<OcdsPlanning>,
    pub awards: Vec<OcdsAward>,
    pub contracts: Vec<OcdsContract>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bids: Option<OcdsBids>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsIdentifier {
    pub scheme: String,
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsParty {
    pub id: String,
    pub name: String,
    pub identifier: OcdsIdentifier,
    pub roles: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsBuyer {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsTender {
    pub id: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(rename = "procuringEntity")]
    pub procuring_entity: OcdsBuyer,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<OcdsItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<OcdsValue>,
    #[serde(rename = "procurementMethod", skip_serializing_if = "Option::is_none")]
    pub procurement_method: Option<String>,
    #[serde(
        rename = "procurementMethodDetails",
        skip_serializing_if = "Option::is_none"
    )]
    pub procurement_method_details: Option<String>,
    #[serde(
        rename = "procurementMethodRationale",
        skip_serializing_if = "Option::is_none"
    )]
    pub procurement_method_rationale: Option<String>,
    #[serde(
        rename = "mainProcurementCategory",
        skip_serializing_if = "Option::is_none"
    )]
    pub main_procurement_category: Option<String>,
    #[serde(rename = "tenderPeriod", skip_serializing_if = "Option::is_none")]
    pub tender_period: Option<OcdsProcurementPeriod>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub milestones: Vec<OcdsMilestone>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tenderers: Vec<OcdsSupplier>,
    #[serde(rename = "numberOfTenderers", skip_serializing_if = "Option::is_none")]
    pub number_of_tenderers: Option<u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub documents: Vec<OcdsDocument>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsProcurementPeriod {
    #[serde(rename = "startDate", skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    #[serde(rename = "endDate", skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsItem {
    pub id: String,
    pub classification: OcdsClassification,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsClassification {
    pub scheme: String,
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsValue {
    pub amount: f64,
    pub currency: String,
}

pub type OcdsAmount = OcdsValue;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsBids {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub details: Vec<OcdsBid>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub statistics: Vec<OcdsBidStatistic>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsBid {
    pub id: String,
    #[serde(rename = "submissionType", skip_serializing_if = "Option::is_none")]
    pub submission_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tenderers: Vec<OcdsSupplier>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<OcdsValue>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsBidStatistic {
    pub id: String,
    pub measure: String,
    pub value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsPlanning {
    pub budget: OcdsBudget,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rationale: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub documents: Vec<OcdsDocument>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub milestones: Vec<OcdsMilestone>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsBudget {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub amount: OcdsValue,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    #[serde(rename = "projectID", skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsDocument {
    pub id: String,
    #[serde(rename = "documentType")]
    pub document_type: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub format: String,
    pub url: String,
    #[serde(rename = "datePublished", skip_serializing_if = "Option::is_none")]
    pub date_published: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsAward {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<OcdsValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub suppliers: Vec<OcdsSupplier>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<OcdsItem>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub documents: Vec<OcdsDocument>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsSupplier {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsContract {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(rename = "awardID")]
    pub award_id: String,
    #[serde(rename = "dateSigned", skip_serializing_if = "Option::is_none")]
    pub date_signed: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<OcdsContractPeriod>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<OcdsValue>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub milestones: Vec<OcdsMilestone>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub amendments: Vec<OcdsAmendment>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub documents: Vec<OcdsDocument>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub implementation: Option<OcdsImplementation>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsImplementation {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub milestones: Vec<OcdsMilestone>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub documents: Vec<OcdsDocument>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transactions: Vec<OcdsTransaction>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsTransaction {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    pub value: OcdsValue,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payer: Option<OcdsPartyReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payee: Option<OcdsPartyReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsPartyReference {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsMilestone {
    pub id: String,
    pub title: String,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub milestone_type: Option<String>,
    #[serde(rename = "dueDate", skip_serializing_if = "Option::is_none")]
    pub due_date: Option<String>,
    #[serde(rename = "dateMet", skip_serializing_if = "Option::is_none")]
    pub date_met: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsContractPeriod {
    #[serde(rename = "startDate", skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    #[serde(rename = "endDate", skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcdsAmendment {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    #[serde(rename = "amendmentRationale", skip_serializing_if = "Option::is_none")]
    pub rationale: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::OcdsPackage;

    #[test]
    fn deserializes_a_sparse_ocds_package_written_by_the_importer() {
        let package: OcdsPackage = serde_json::from_str(
            r#"{
                "uri": "https://example.test/package",
                "version": "1.1",
                "publishedDate": "2026-01-01T00:00:00Z",
                "publisher": {"name": "VigIA", "uri": "https://example.test"},
                "license": "https://creativecommons.org/licenses/by/4.0/",
                "extensions": [],
                "releases": [{
                    "ocid": "ocds-test-1",
                    "id": "ocds-test-1-2026-01-01",
                    "date": "2026-01-01T00:00:00Z",
                    "tag": ["planning", "tender"],
                    "initiationType": "tender",
                    "language": "es",
                    "parties": [],
                    "buyer": {"id": "CO-NIT-1", "name": "Entidad"},
                    "tender": {
                        "id": "PROC-1",
                        "title": "Proceso",
                        "procuringEntity": {"id": "CO-NIT-1", "name": "Entidad"}
                    },
                    "awards": [],
                    "contracts": []
                }]
            }"#,
        )
        .expect("sparse OCDS package should deserialize");

        assert_eq!(package.releases.len(), 1);
        assert!(package.releases[0].tender.items.is_empty());
    }
}
