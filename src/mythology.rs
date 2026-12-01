use std::fmt::Display;

use clap::ValueEnum;
use csv::Reader;
use serde::{Deserialize, Deserializer};

const _ROWS: usize = 4096;
pub const DATA: &[u8] = include_bytes!("../assets/mythology.csv");

#[derive(Debug, Deserialize, ValueEnum, PartialEq, Eq, Clone, Copy)]
pub enum Pantheon {
    #[serde(rename = "African mythology")]
    African,
    #[serde(rename = "Australian aboriginal mythology")]
    AustralianAboriginal,
    #[serde(rename = "Aztec mythology")]
    Aztec,
    #[serde(rename = "Baltic mythology")]
    Baltic,
    #[serde(rename = "Buddhist mythology")]
    Buddhist,
    #[serde(rename = "Canaanite mythology")]
    Canaanite,
    #[serde(rename = "Caribbean mythology")]
    Caribbean,
    #[serde(rename = "Celtic mythology")]
    Celtic,
    #[serde(rename = "Chinese mythology")]
    Chinese,
    #[serde(rename = "Egyptian mythology")]
    Egyptian,
    #[serde(rename = "Etruscan mythology")]
    Etruscan,
    #[serde(rename = "Finnish mythology")]
    Finnish,
    #[serde(rename = "Germanic mythology")]
    Germanic,
    #[serde(rename = "Greek mythology")]
    Greek,
    #[serde(rename = "Hawaiian mythology")]
    Hawaiian,
    #[serde(rename = "Hindu mythology")]
    Hindu,
    #[serde(rename = "Hittite mythology")]
    Hittite,
    #[serde(rename = "Inca mythology")]
    Inca,
    #[serde(rename = "Indonesian mythology")]
    Indonesian,
    #[serde(rename = "Japanese mythology")]
    Japanese,
    #[serde(rename = "Latvian mythology")]
    Latvian,
    #[serde(rename = "Lithuanian mythology")]
    Lithuanian,
    #[serde(rename = "Maori mythology")]
    Maori,
    #[serde(rename = "Maya mythology")]
    Maya,
    #[serde(rename = "Melanesian mythology")]
    Melanesian,
    #[serde(rename = "Mesoamerican mythology")]
    Mesoamerican,
    #[serde(rename = "Mesopotamian mythology")]
    Mesopotamian,
    #[serde(rename = "Micronesian mythology")]
    Micronesian,
    #[serde(rename = "Middle-eastern mythology")]
    MiddleEastern,
    #[serde(rename = "Native American mythology")]
    NativeAmerican,
    #[serde(rename = "Norse mythology")]
    Norse,
    #[serde(rename = "Oceanic mythology")]
    Oceanic,
    #[serde(rename = "Polynesian mythology")]
    Polynesian,
    #[serde(rename = "Roman mythology")]
    Roman,
    #[serde(rename = "Siberian mythology")]
    Siberian,
    #[serde(rename = "Slavic mythology")]
    Slavic,
    #[serde(rename = "South American mythology")]
    SouthAmerican,
    #[serde(rename = "Southeast Asian mythology")]
    SoutheastAsian,
    #[serde(rename = "Sámi mythology")]
    Sami,
    #[serde(rename = "Thai mythology")]
    Thai,
    #[serde(rename = "Vodou mythology")]
    Vodou,
    #[serde(rename = "Yoruba mythology")]
    Yoruba,
}

#[derive(Deserialize, Debug)]
pub struct Character {
    pub name: Box<str>,
    pub pantheon: Pantheon,
    #[serde(rename(deserialize = "url"))]
    pub _url: Box<str>,
    pub title: Box<str>,
    #[serde(rename(deserialize = "alternatives"))]
    #[serde(deserialize_with = "deserialize_alts")]
    pub alts: Box<[Box<str>]>,
}

impl Display for Character {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} - {} ({}) [{}]",
            self.name,
            self.title,
            self.pantheon.to_possible_value().unwrap().get_name(),
            self.alts
                .iter()
                .map(Box::as_ref)
                .collect::<Box<[&str]>>()
                .join(", ")
        )
    }
}

fn deserialize_alts<'a, D>(d: D) -> Result<Box<[Box<str>]>, D::Error>
where
    D: Deserializer<'a>,
{
    let value = String::deserialize(d)?;

    if value.trim().is_empty() || value.trim().eq_ignore_ascii_case("nan") {
        return Ok(Box::new([]));
    }

    Ok(value
        .split(',')
        .map(|s| s.trim().to_string().into_boxed_str())
        .filter(|s| !s.is_empty())
        .collect())
}

pub fn parse() -> csv::DeserializeRecordsIntoIter<&'static [u8], Character> {
    Reader::from_reader(DATA).into_deserialize()
}
