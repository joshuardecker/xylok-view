use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Benchmark {
    #[serde(rename = "@id")]
    pub id: Option<String>,
    #[serde(rename = "@lang", alias = "@xml:lang")]
    pub lang: Option<String>,
    #[serde(rename = "@style", alias = "@style-href")]
    pub style: Option<String>,
    #[serde(default, rename = "status")]
    pub statuses: Vec<Status>,
    #[serde(default, rename = "title")]
    pub titles: Vec<TextWithLang>,
    #[serde(default, rename = "description")]
    pub descriptions: Vec<TextWithLang>,
    #[serde(default, rename = "notice")]
    pub notices: Vec<Notice>,
    #[serde(default, rename = "front-matter")]
    pub front_matters: Vec<TextWithLang>,
    #[serde(default, rename = "rear-matter")]
    pub rear_matters: Vec<TextWithLang>,
    #[serde(default, rename = "reference")]
    pub references: Vec<Reference>,
    #[serde(default, rename = "plain-text")]
    pub plain_texts: Vec<PlainText>,
    #[serde(default, rename = "version")]
    pub versions: Vec<Version>,
    #[serde(default, rename = "Profile")]
    pub profiles: Vec<Profile>,
    #[serde(default, rename = "Group")]
    pub groups: Vec<Group>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TextWithLang {
    #[serde(rename = "@lang", alias = "@xml:lang")]
    pub lang: Option<String>,
    #[serde(rename = "$text")]
    pub text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Status {
    #[serde(rename = "@date")]
    pub date: Option<String>,
    #[serde(rename = "$text")]
    pub text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Notice {
    #[serde(rename = "@id")]
    pub id: Option<String>,
    #[serde(rename = "@lang", alias = "@xml:lang")]
    pub lang: Option<String>,
    #[serde(rename = "$text")]
    pub text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlainText {
    #[serde(rename = "@id")]
    pub id: Option<String>,
    #[serde(rename = "$text")]
    pub text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Version {
    #[serde(rename = "$text")]
    pub text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Reference {
    #[serde(rename = "@href")]
    pub href: Option<String>,
    #[serde(default, rename = "title")]
    pub titles: Vec<TextWithLang>,
    #[serde(default, rename = "publisher")]
    pub publishers: Vec<String>,
    #[serde(default, rename = "source")]
    pub sources: Vec<String>,
    #[serde(rename = "$text")]
    pub text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Profile {
    #[serde(rename = "@id")]
    pub id: Option<String>,
    #[serde(default, rename = "title")]
    pub titles: Vec<TextWithLang>,
    #[serde(default, rename = "description")]
    pub descriptions: Vec<TextWithLang>,
    #[serde(default, rename = "select")]
    pub selects: Vec<Select>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Select {
    #[serde(rename = "@idref")]
    pub idref: Option<String>,
    #[serde(rename = "@selected")]
    pub selected: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Group {
    #[serde(rename = "@id")]
    pub id: Option<String>,
    #[serde(rename = "@class")]
    pub class: Option<String>,
    #[serde(rename = "@selected")]
    pub selected: Option<String>,
    #[serde(default, rename = "title")]
    pub titles: Vec<TextWithLang>,
    #[serde(default, rename = "description")]
    pub descriptions: Vec<TextWithLang>,
    #[serde(default, rename = "Rule")]
    pub rules: Vec<Rule>,
    #[serde(default, rename = "Group")]
    pub groups: Vec<Group>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Rule {
    #[serde(rename = "@id")]
    pub id: Option<String>,
    #[serde(rename = "@severity")]
    pub severity: Option<String>,
    #[serde(rename = "@weight")]
    pub weight: Option<String>,
    #[serde(rename = "@role")]
    pub role: Option<String>,
    #[serde(rename = "@selected")]
    pub selected: Option<String>,
    #[serde(default, rename = "version")]
    pub versions: Vec<Version>,
    #[serde(default, rename = "title")]
    pub titles: Vec<TextWithLang>,
    #[serde(default, rename = "description")]
    pub descriptions: Vec<String>,
    #[serde(default, rename = "reference")]
    pub references: Vec<Reference>,
    #[serde(default, rename = "ident")]
    pub idents: Vec<Ident>,
    #[serde(default, rename = "fixtext")]
    pub fixtexts: Vec<Fixtext>,
    #[serde(default, rename = "fix")]
    pub fixes: Vec<Fix>,
    #[serde(default, rename = "check")]
    pub checks: Vec<Check>,
    #[serde(default, rename = "rationale")]
    pub rationales: Vec<TextWithLang>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Ident {
    #[serde(rename = "@system")]
    pub system: Option<String>,
    #[serde(rename = "$text")]
    pub text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Fixtext {
    #[serde(rename = "@fixref")]
    pub fixref: Option<String>,
    #[serde(rename = "@lang", alias = "@xml:lang")]
    pub lang: Option<String>,
    #[serde(rename = "$text")]
    pub text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Fix {
    #[serde(rename = "@id")]
    pub id: Option<String>,
    #[serde(rename = "@strategy")]
    pub strategy: Option<String>,
    #[serde(rename = "@disruption")]
    pub disruption: Option<String>,
    #[serde(rename = "@system")]
    pub system: Option<String>,
    #[serde(rename = "$text")]
    pub text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Check {
    #[serde(rename = "@system")]
    pub system: Option<String>,
    #[serde(default, rename = "check-content")]
    pub check_contents: Vec<String>,
}

#[cfg(test)]
mod test {
    use std::io::{Cursor, Read};

    use zip::ZipArchive;

    use super::*;

    #[test]
    fn load_xccdfv1_1() {
        let xccdf_bytes = include_bytes!("../assets/U_RHEL_8_V2R6_STIG.zip");

        let cursor = Cursor::new(xccdf_bytes);
        let mut archive = ZipArchive::new(cursor).unwrap();

        for i in 0..archive.len() {
            let mut file = archive.by_index(i).unwrap();

            if file.is_dir() {
                continue;
            }

            if file
                .enclosed_name()
                .unwrap()
                .to_string_lossy()
                .ends_with(".xml")
            {
                let mut buffer = String::new();
                file.read_to_string(&mut buffer).unwrap();

                let _xccdf: Benchmark =
                    quick_xml::de::from_str(&buffer).expect("failed to parse xccdf file");
            }
        }
    }
}
