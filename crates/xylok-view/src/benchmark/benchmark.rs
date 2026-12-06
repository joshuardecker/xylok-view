use std::collections::BTreeMap;

use wincode::{SchemaRead, SchemaWrite};

#[derive(Debug, Clone, PartialEq, Eq, SchemaRead, SchemaWrite)]
pub struct Benchmark {
    /// Unique identifier for this benchmark.
    pub id: String,
    /// Human-readable title of the benchmark.
    pub title: String,
    pub rules: BTreeMap<String, Rule>,
}

impl Benchmark {
    /// Load a benchmark from a compressed data form.
    pub fn from_compact_bytes(compressed: &[u8]) -> anyhow::Result<Benchmark> {
        let bytes = zstd::decode_all(compressed)?;
        let benchmark: Benchmark = wincode::deserialize(&bytes)?;

        Ok(benchmark)
    }

    /// Get the compressed data form of this benchmark.
    pub fn to_compact_bytes(&self) -> anyhow::Result<Vec<u8>> {
        let bytes = wincode::serialize(&self)?;
        let compressed = zstd::encode_all(&*bytes, 3)?;

        Ok(compressed)
    }
}

/// Across the various formats that can load rules, not every field is a
/// guarantee. Up to the display to handle missing fields, and communicate that
/// to the user.
#[derive(Debug, Clone, PartialEq, Eq, SchemaRead, SchemaWrite)]
pub struct Rule {
    /// Group identifier for this rule (often the Vuln_Num in DISA formats).
    pub group_id: String,
    /// Globally unique rule identifier.
    pub rule_id: String,
    /// STIG-specific rule version identifier, if present.
    pub stig_id: Option<String>,
    /// Severity level assigned to this rule.
    pub severity: String,
    /// Human-readable title summarizing the rule.
    pub title: Option<String>,
    /// Description of the vulnerability or risk this rule addresses.
    pub vuln_discussion: Option<String>,
    /// Manual or automated check instructions for compliance verification.
    pub check_text: Option<String>,
    /// Remediation steps to bring the system into compliance.
    pub fix_text: Option<String>,
    /// XCCDF weight value, if provided by the source.
    pub weight: String,
    /// List of CCI (Control Correlation Identifier) references.
    pub cci_refs: Option<Vec<String>>,
    /// Known false positive guidance, if any.
    pub false_positives: Option<String>,
    /// Known false negative guidance, if any.
    pub false_negatives: Option<String>,
    /// Whether this finding is considered documentable.
    pub documentable: Option<bool>,
    /// Review status from a CKL checklist, if available.
    pub ckl_status: Option<CKLStatus>,
}

/// The compliance status finding of a single check in a CKL or CKLB.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, SchemaRead, SchemaWrite, Hash)]
pub enum CKLStatus {
    NotAFinding,
    Open,
    NotApplicable,
    NotReviewed,
}
