use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CKLB {
    pub cklb_version: Option<String>,
    pub title: Option<String>,
    pub id: Option<String>,
    pub mode: Option<i64>,
    pub active: Option<bool>,
    pub has_path: Option<bool>,
    pub target_data: Option<CKLBTargetData>,
    #[serde(default)]
    pub stigs: Vec<CKLBBenchmark>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CKLBTargetData {
    pub target_type: Option<String>,
    pub host_name: Option<String>,
    pub ip_address: Option<String>,
    pub mac_address: Option<String>,
    pub fqdn: Option<String>,
    pub comments: Option<String>,
    pub role: Option<String>,
    pub is_web_database: Option<bool>,
    pub technology_area: Option<String>,
    pub web_db_site: Option<String>,
    pub web_db_instance: Option<String>,
    pub classification: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CKLBBenchmark {
    pub stig_name: Option<String>,
    pub display_name: Option<String>,
    pub stig_id: Option<String>,
    pub release_info: Option<String>,
    pub version: Option<String>,
    pub uuid: Option<String>,
    pub size: Option<i64>,
    #[serde(default)]
    pub rules: Vec<CKLBRule>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CKLBRule {
    pub uuid: Option<String>,
    pub stig_uuid: Option<String>,
    pub group_id: Option<String>,
    pub group_id_src: Option<String>,
    pub rule_id: Option<String>,
    pub rule_id_src: Option<String>,
    pub target_key: Option<String>,
    pub stig_ref: Option<String>,
    pub weight: Option<String>,
    pub classification: Option<String>,
    pub severity: Option<String>,
    pub rule_version: Option<String>,
    pub rule_title: Option<String>,
    pub fix_text: Option<String>,
    pub reference_identifier: Option<String>,
    pub group_title: Option<String>,
    pub false_positives: Option<String>,
    pub false_negatives: Option<String>,
    pub discussion: Option<String>,
    pub check_content: Option<String>,
    pub documentable: Option<String>,
    pub mitigations: Option<String>,
    pub potential_impacts: Option<String>,
    pub third_party_tools: Option<String>,
    pub mitigation_control: Option<String>,
    pub responsibility: Option<String>,
    pub security_override_guidance: Option<String>,
    pub ia_controls: Option<String>,
    pub check_content_ref: Option<String>,
    #[serde(default)]
    pub legacy_ids: Vec<String>,
    #[serde(default)]
    pub ccis: Vec<String>,
    #[serde(default)]
    pub group_tree: Vec<CKLBGroupTreeEntry>,
    #[serde(rename = "createdAt")]
    pub created_at: Option<String>,
    #[serde(rename = "updatedAt")]
    pub updated_at: Option<String>,
    pub status: Option<CKLStatus>,
    pub comments: Option<String>,
    pub finding_details: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CKLBGroupTreeEntry {
    pub id: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CKLStatus {
    NotAFinding,
    Open,
    NotApplicable,
    NotReviewed,
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn load_cklb() {
        let cklb_str = include_str!("../assets/check.cklb");

        let _cklb: CKLB = serde_json::from_str(cklb_str).expect("failed to load the cklb");
    }
}
