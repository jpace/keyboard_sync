use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum VendorProductId {
    Int(u64),
    Str(String),
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViaLayout {
    pub name: String,
    pub vendor_product_id: VendorProductId,
    #[serde(default)]
    pub macros: Vec<Value>,
    pub layers: Vec<Vec<String>>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

pub fn parse_via_layout(json: &str) -> Result<ViaLayout, serde_json::Error> {
    serde_json::from_str(json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_via_layout_json() {
        let json = r#"
        {
          "name": "Cloud Nine C979",
          "vendorProductId": "0x12345678",
          "macros": [""],
          "layers": [
            ["KC_ESC", "KC_A", "KC_COMM", "KC_TRNS"]
          ]
        }
        "#;

        let layout = parse_via_layout(json).unwrap();
        assert_eq!(layout.name, "Cloud Nine C979");
        assert_eq!(layout.layers.len(), 1);
        assert_eq!(layout.layers[0][2], "KC_COMM");
    }

    #[test]
    fn parses_real_c979_file() {
        let json = include_str!("../testdata/cloud_nine_c979_ergopro.layout.json");
        let layout = parse_via_layout(json).unwrap();
        assert!(!layout.layers.is_empty());
    }

    #[test]
    fn inspect_c979_keycodes() {
        let json = include_str!("../testdata/cloud_nine_c979_ergopro.layout.json");
        let layout = parse_via_layout(json).unwrap();

        for (i, layer) in layout.layers.iter().enumerate() {
            let active: Vec<&String> = layer
                .iter()
                .filter(|k| *k != "KC_TRNS" && *k != "KC_NO")
                .collect();
            println!("Layer {i}: {} active keys -> {:?}", active.len(), active);
        }
    }
}
