use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use crate::qmk::translate_qmk;

pub fn format_via_layout(layout: &ViaLayout) -> String {
    let mut sections = Vec::new();

    for (layer_idx, layer) in layout.layers.iter().enumerate() {
        let keys: Vec<String> = layer
            .iter()
            .enumerate()
            .filter(|(_, raw)| *raw != "KC_TRNS" && *raw != "KC_NO")
            .map(|(key_idx, raw)| format!("[{:>3}] {}", key_idx, translate_qmk(raw)))
            .collect();

        sections.push(format!(
            "=== Layer {layer_idx} ({} active keys) ===\n{}",
            keys.len(),
            keys.join("\n")
        ));
    }

    sections.join("\n\n")
}

const C979_COLS: usize = 16;
const C979_LEFT_COLS: usize = 8;

pub fn format_layer_grid(layer: &[String], cols: usize) -> String {
    let translated: Vec<String> = layer
        .iter()
        .map(|raw| match raw.as_str() {
            "KC_TRNS" => String::from("▽"),
            "KC_NO" => String::from("·"),
            _ => translate_qmk(raw),
        })
        .collect();

    let cell_width = translated
        .iter()
        .map(|s| s.chars().count())
        .max()
        .unwrap_or(1)
        .max(3);

    translated
        .chunks(cols)
        .enumerate()
        .map(|(row_idx, row)| {
            let cells: Vec<String> = row
                .iter()
                .map(|cell| format!("{:^width$}", cell, width = cell_width))
                .collect();
            format!("Row {row_idx:2}: {}", cells.join(" │ "))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn format_all_grids(layout: &ViaLayout, cols: usize) -> String {
    let translated_layers: Vec<Vec<String>> = layout
        .layers
        .iter()
        .map(|layer| {
            layer
                .iter()
                .map(|raw| match raw.as_str() {
                    "KC_TRNS" => String::from("▽"),
                    "KC_NO" => String::from("·"),
                    _ => translate_qmk(raw),
                })
                .collect()
        })
        .collect();

    // let shared_width = translated_layers
    //     .iter()
    //     .flatten()
    //     .map(|s| s.chars().count())
    //     .max()
    //     .unwrap_or(3);

    let shared_width = 12;

    translated_layers
        .iter()
        .enumerate()
        .map(|(idx, cells)| {
            format!(
                "=== Layer {idx} ===\n{}",
                render_grid(cells, cols, shared_width)
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn render_grid_orig(cells: &[String], cols: usize, width: usize) -> String {
    let rows: Vec<&[String]> = cells.chunks(cols).collect();

    // If this is a 12-row split matrix (6 left rows + 6 right rows), stitch halves side-by-side
    if rows.len() == 12 && cols >= C979_LEFT_COLS {
        return rows[..6]
            .iter()
            .zip(rows[6..].iter())
            .enumerate()
            .map(|(row_idx, (left, right))| {
                let left_str = format_row_cells(&left[..C979_LEFT_COLS], width);
                let right_str = format_row_cells(right, width);
                format!("Row {row_idx}: {left_str}  ║  {right_str}")
            })
            .collect::<Vec<_>>()
            .join("\n");
    }

    // Fallback for non-split matrices
    rows.iter()
        .enumerate()
        .map(|(row_idx, row)| format!("Row {row_idx:2}: {}", format_row_cells(row, width)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn render_grid(cells: &[String], cols: usize, width: usize) -> String {
    let rows: Vec<&[String]> = cells.chunks(cols).collect();

    if rows.len() >= 13 && cols >= C979_LEFT_COLS {
        return rows[..6]
            .iter()
            .zip(rows[7..13].iter())
            .enumerate()
            .map(|(row_idx, (left, right))| {
                let left_str = format_row_cells(&left[..C979_LEFT_COLS], width);
                let right_str = format_row_cells(right, width);
                format!("Row {row_idx}: {left_str}  ║  {right_str}")
            })
            .collect::<Vec<_>>()
            .join("\n");
    }

    rows.iter()
        .enumerate()
        .map(|(row_idx, row)| format!("Row {row_idx:2}: {}", format_row_cells(row, width)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn format_row_cells(row: &[String], width: usize) -> String {
    row.iter()
        .map(|cell| format!("{:^width$.width$}", cell, width = width))
        .collect::<Vec<_>>()
        .join(" │ ")
}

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

    #[test]
    fn formats_real_c979_layers() {
        let json = include_str!("../testdata/cloud_nine_c979_ergopro.layout.json");
        let layout = parse_via_layout(json).unwrap();
        println!("{}", format_via_layout(&layout));
    }

    #[test]
    fn prints_c979_layer_grids() {
        let json = include_str!("../testdata/cloud_nine_c979_ergopro.layout.json");
        let layout = parse_via_layout(json).unwrap();

        for layer_idx in [2, 3] {
            println!("=== Layer {layer_idx} Grid ===");
            println!("{}\n", format_layer_grid(&layout.layers[layer_idx], C979_COLS));
        }
    }

    #[test]
    fn prints_c979_all_layers_grids() {
        let json = include_str!("../testdata/cloud_nine_c979_ergopro.layout.json");
        let layout = parse_via_layout(json).unwrap();
        println!("{}\n", format_all_grids(&layout, C979_COLS));
    }

    #[test]
    fn renders_c979_layer_grid() {
        let json = include_str!("../testdata/cloud_nine_c979_ergopro.layout.json");
        let layout = parse_via_layout(json).unwrap();

        for layer_idx in [2, 3] {
            println!("=== Layer {layer_idx} Grid ===");
            println!("{}\n", render_grid(&layout.layers[layer_idx], C979_COLS, 11));
        }
    }
}
