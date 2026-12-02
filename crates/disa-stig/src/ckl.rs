use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Checklist {
    #[serde(default, rename = "ASSET")]
    pub assets: Vec<Asset>,
    #[serde(default, rename = "STIGS")]
    pub stigs: Vec<Stigs>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Asset {
    #[serde(rename = "ROLE")]
    pub role: Option<String>,
    #[serde(rename = "ASSET_TYPE")]
    pub asset_type: Option<String>,
    #[serde(rename = "HOST_NAME")]
    pub host_name: Option<String>,
    #[serde(rename = "HOST_IP")]
    pub host_ip: Option<String>,
    #[serde(rename = "HOST_MAC")]
    pub host_mac: Option<String>,
    #[serde(rename = "HOST_FQDN")]
    pub host_fqdn: Option<String>,
    #[serde(rename = "TECH_AREA")]
    pub tech_area: Option<String>,
    #[serde(rename = "TARGET_KEY")]
    pub target_key: Option<String>,
    #[serde(rename = "WEB_OR_DATABASE")]
    pub web_or_database: Option<String>,
    #[serde(rename = "WEB_DB_SITE")]
    pub web_db_site: Option<String>,
    #[serde(rename = "WEB_DB_INSTANCE")]
    pub web_db_instance: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Stigs {
    #[serde(default, rename = "iSTIG")]
    pub istigs: Vec<IStig>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct IStig {
    #[serde(default, rename = "STIG_INFO")]
    pub stig_infos: Vec<StigInfo>,
    #[serde(default, rename = "VULN")]
    pub vulns: Vec<Vuln>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StigInfo {
    #[serde(default, rename = "SI_DATA")]
    pub si_data: Vec<SiData>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SiData {
    #[serde(rename = "SID_NAME")]
    pub sid_name: Option<String>,
    #[serde(rename = "SID_DATA")]
    pub sid_data: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Vuln {
    #[serde(default, rename = "STIG_DATA")]
    pub stig_data: Vec<StigData>,
    #[serde(rename = "STATUS")]
    pub status: Option<String>,
    #[serde(rename = "FINDING_DETAILS")]
    pub finding_details: Option<String>,
    #[serde(rename = "COMMENTS")]
    pub comments: Option<String>,
    #[serde(rename = "SEVERITY_OVERRIDE")]
    pub severity_override: Option<String>,
    #[serde(rename = "SEVERITY_JUSTIFICATION")]
    pub severity_justification: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StigData {
    #[serde(rename = "VULN_ATTRIBUTE")]
    pub vuln_attribute: Option<String>,
    #[serde(rename = "ATTRIBUTE_DATA")]
    pub attribute_data: Option<String>,
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn load_ckl() {
        let ckl_str = include_str!("../assets/check.ckl");

        let _ckl: Checklist = quick_xml::de::from_str(ckl_str).expect("failed to load the ckl");
    }
}
