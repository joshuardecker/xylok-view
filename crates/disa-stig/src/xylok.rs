use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct XylokToml {
    pub format: i64,
    pub tags: Vec<String>,
    pub benchmark: XylokBenchmark,
    pub versions: Vec<XylokVersion>,
    pub checks: Vec<XylokRule>,
    //
    // ... omits fields like packed data and auto run detectors.
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct XylokBenchmark {
    pub pk: Option<String>,
    pub benchmark_id: Option<String>,
    pub title: Option<String>,
    pub short_title: Option<String>,
    pub tombstone: Option<bool>,
    pub sunset: Option<bool>,
    pub source: Option<String>,
    pub is_protected: Option<bool>,
    #[serde(default)]
    pub alternate_benchmark_ids: Vec<String>,
    #[serde(default)]
    pub questions: Vec<XylokQuestion>,
    pub has_scc_benchmark: Option<bool>,
    #[serde(default)]
    pub matching_software_versions: Vec<XylokSoftwareMatcher>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct XylokQuestion {
    pub pk: String,
    pub required_for_collection: bool,
    pub required_for_analysis: bool,
    pub automatic_collection: HashMap<String, String>,
    pub description: String,
    pub question: String,
    pub processing_id: String,
    pub answer_type: String,
    pub answer_choices: Vec<String>,
    pub answer_regex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct XylokSoftwareMatcher {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct XylokVersion {
    pub date: String,
    pub check_pks: HashSet<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct XylokRule {
    pub pk: Option<String>,
    pub title: Option<String>,
    pub human_id: Option<String>,
    pub group_title: Option<String>,
    pub nist_impact: Option<XylokSeverity>,
    pub has_scc_check: Option<bool>,
    pub vulnerability_id: Option<String>,
    pub rule_id: Option<String>,
    pub verified_date: Option<String>,
    pub content: Option<String>,
    pub discussion: Option<String>,
    pub fix: Option<String>,
    pub expert: Option<String>,
    #[serde(default)]
    pub ccis: Vec<u64>,
    #[serde(default)]
    pub similar_checks: Vec<String>,
    //
    // ... commands and post processing information are not loaded.
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(try_from = "u64", into = "u64")]
pub enum XylokSeverity {
    Unknown,
    VeryLow,
    Low,
    Medium,
    High,
    VeryHigh,
}

impl From<XylokSeverity> for u64 {
    fn from(value: XylokSeverity) -> u64 {
        match value {
            XylokSeverity::Unknown => 0,
            XylokSeverity::VeryLow => 1,
            XylokSeverity::Low => 2,
            XylokSeverity::Medium => 3,
            XylokSeverity::High => 4,
            XylokSeverity::VeryHigh => 5,
        }
    }
}

impl TryFrom<u64> for XylokSeverity {
    type Error = String;

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(XylokSeverity::Unknown),
            1 => Ok(XylokSeverity::VeryLow),
            2 => Ok(XylokSeverity::Low),
            3 => Ok(XylokSeverity::Medium),
            4 => Ok(XylokSeverity::High),
            5 => Ok(XylokSeverity::VeryHigh),
            _ => Err(format!("unknown severity: {value}")),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn load_xylok_toml() {
        let xylok_toml_bytes = include_bytes!("../assets/packed.toml");

        let _xylok_toml: XylokToml =
            toml::from_slice(xylok_toml_bytes).expect("failed to load the xylok toml");
    }
}
