use std::collections::BTreeMap;

use disa_stig::xylok::{XylokSeverity, XylokToml};

use crate::benchmark::{Benchmark, Error, Rule};

/// Attempt to load the bytes of a xylok toml into the benchmark type.
pub fn load_xylok(data: &[u8]) -> Result<Benchmark, Error> {
    let Ok(xylok_toml) = toml::from_slice::<XylokToml>(data) else {
        return Err(Error::BadFile);
    };

    let Some(id) = xylok_toml.benchmark.benchmark_id else {
        return Err(Error::MissingRequiredData);
    };

    let Some(title) = xylok_toml.benchmark.title else {
        return Err(Error::MissingRequiredData);
    };

    let mut rules = BTreeMap::new();

    let mut versions = xylok_toml.versions;
    versions.sort_by(|a, b| a.date.cmp(&b.date));

    let Some(newest_version) = versions.last() else {
        return Err(Error::MissingRequiredData);
    };

    for check in xylok_toml.checks {
        let Some(pk) = check.pk else {
            log::warn!("a check in the xylok toml was missing a pk value");
            continue;
        };

        // Continue if this check is not contained in this version.
        if !newest_version.check_pks.contains(&pk) {
            continue;
        }

        let Some(group_id) = check.vulnerability_id else {
            log::warn!("a check in the xylok toml was missing the vulnerability_id");
            continue;
        };
        let Some(rule_id) = check
            .rule_id
            .map(|rule_id| rule_id.strip_suffix("_rule").unwrap_or(&rule_id).to_owned())
        else {
            log::warn!("a check in the xylok toml was missing the rule_id");
            continue;
        };
        let stig_id = check.human_id;

        let severity = match check.nist_impact {
            Some(XylokSeverity::VeryLow) => "Very Low".to_string(),
            Some(XylokSeverity::Low) => "Low".to_string(),
            Some(XylokSeverity::Medium) => "Medium".to_string(),
            Some(XylokSeverity::High) => "High".to_string(),
            Some(XylokSeverity::VeryHigh) => "Very High".to_string(),
            Some(XylokSeverity::Unknown) => "Unknown".to_string(),
            None => "Unknown".to_string(),
        };

        let title = check.title;
        let vuln_discussion = check.discussion;
        let check_text = check.content;
        let fix_text = check.fix;
        let weight = "Unknown".to_string();

        let cci_refs: Option<Vec<String>> = if check.ccis.is_empty() {
            None
        } else {
            Some(check.ccis.iter().map(|cci| cci.to_string()).collect())
        };

        rules.insert(
            group_id.clone(),
            Rule {
                group_id,
                rule_id,
                stig_id,
                severity,
                title,
                vuln_discussion,
                check_text,
                fix_text,
                weight,
                cci_refs,
                false_positives: None,
                false_negatives: None,
                documentable: None,
                ckl_status: None,
            },
        );
    }

    Ok(Benchmark { id, title, rules })
}
