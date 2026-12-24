use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq, Clone, Serialize, Deserialize)]
pub struct KeyEntry {
    pub row: usize,
    pub col: usize,
    pub val: u16,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct KeychronLayout {
    pub keymap: Vec<Vec<KeyEntry>>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

pub fn parse_keychron_layout(json: &str) -> Result<KeychronLayout, serde_json::Error> {
    serde_json::from_str(json)
}

pub fn decode_qmk_u16(val: u16) -> String {
    match val {
        0 => String::from("·"),
        1 => String::from("▽"),

        // Modifier + basic keycode (0x0100..=0x1FFF)
        0x0100..=0x1FFF => {
            let mods = (val >> 8) as u8;
            let key = (val & 0x00FF) as u8;

            let ctrl = (mods & 0x01) != 0;
            let shift = (mods & 0x02) != 0;
            let alt = (mods & 0x04) != 0;
            let super_key = (mods & 0x08) != 0;

            let mut mod_str = match (ctrl, shift, alt, super_key) {
                (true, true, true, true) => String::from("HYPR"),
                (true, true, true, false) => String::from("MEH"),
                _ => {
                    let mut s = String::new();
                    if ctrl { s.push('C'); }
                    if shift { s.push('S'); }
                    if alt { s.push('A'); }
                    if super_key { s.push('G'); }
                    s
                }
            };

            // If the inner key is itself a modifier (e.g., 995 = C(S(KC_LGUI))), fold it into the modifier list!
            match key {
                224 | 228 if !ctrl => mod_str.insert(0, 'C'),
                225 | 229 if !shift => mod_str.push('S'),
                226 | 230 if !alt => mod_str.push('A'),
                227 | 231 if !super_key => mod_str.push('G'),
                _ => {
                    let inner = decode_hid_u8(key);
                    return format!("{mod_str}+{inner}");
                }
            }

            // Re-check if folding the inner modifier formed HYPR or MEH
            match mod_str.as_str() {
                "CSAG" => String::from("HYPR"),
                "CSA" => String::from("MEH"),
                _ => mod_str,
            }
        }

        // Momentary layer MO(n) (0x5220..=0x523F)
        0x5220..=0x523F => format!("MO({})", val & 0x001F),

        // Macros MACRO(n) (0x7700..=0x77FF)
        0x7700..=0x77FF => format!("MACRO({})", val & 0x00FF),

        // Basic 8-bit HID codes
        0x0002..=0x00FF => decode_hid_u8(val as u8),

        // QMK RGB Matrix controls (0x7820..=0x782A / 30752..=30762)
        0x7820 => "RGB_TOG".into(),
        0x7821 => "RGB_MOD".into(),
        0x7822 => "RGB_RMOD".into(),
        0x7823 => "RGB_HUI".into(),
        0x7824 => "RGB_HUD".into(),
        0x7825 => "RGB_SAI".into(),
        0x7826 => "RGB_SAD".into(),
        0x7827 => "RGB_VAI".into(),
        0x7828 => "RGB_VAD".into(),
        0x7829 => "RGB_SPI".into(),
        0x782A => "RGB_SPD".into(),

        // Keychron wireless & custom keys (0x7E00.. / 32256..)
        0x7E00 => "BT_HST1".into(),
        0x7E01 => "BT_HST2".into(),
        0x7E02 => "BT_HST3".into(),
        0x7E04 => "P2P4G".into(),
        0x7E0E => "MISSION".into(),
        0x7E11 => "LAUNCH".into(),
        0x7E17 => "SIRI".into(),
        0x7E1A => "WIN_LCK".into(),
        0x7E1B => "BAT_LVL".into(),

        // RGB / Keychron custom codes
        other => format!("0x{other:04X}"),
    }
}

fn decode_hid_u8(code: u8) -> String {
    match code {
        4..=29 => ((b'A' + (code - 4)) as char).to_string(),
        30..=38 => ((b'1' + (code - 30)) as char).to_string(),
        39 => "0".into(),
        40 => "Enter".into(),
        41 => "Esc".into(),
        42 => "Bksp".into(),
        43 => "Tab".into(),
        44 => "Space".into(),
        45 => "-".into(),
        46 => "=".into(),
        47 => "[".into(),
        48 => "]".into(),
        49 => "\\".into(),
        51 => ";".into(),
        52 => "'".into(),
        53 => "`".into(),
        54 => ",".into(),
        55 => ".".into(),
        56 => "/".into(),
        57 => "CapsLock".into(),
        58..=69 => format!("F{}", code - 57),
        70 => "PrtSc".into(),
        71 => "ScrLk".into(),
        72 => "Pause".into(),
        73 => "Ins".into(),
        74 => "Home".into(),
        75 => "PgUp".into(),
        76 => "Del".into(),
        77 => "End".into(),
        78 => "PgDn".into(),
        79 => "Right".into(),
        80 => "Left".into(),
        81 => "Down".into(),
        82 => "Up".into(),
        83 => "NumLock".into(),
        84 => "Num/".into(),
        85 => "Num*".into(),
        86 => "Num-".into(),
        87 => "Num+".into(),
        88 => "NumEnter".into(),
        89..=97 => format!("Num{}", code - 88),
        98 => "Num0".into(),
        99 => "Num.".into(),
        104 => "F13".into(),
        105 => "F14".into(),
        106 => "F15".into(),
        107 => "F16".into(),
        168 => "Mute".into(),
        169 => "Vol+".into(),
        170 => "Vol-".into(),
        171 => "Play".into(),
        172 => "Next".into(),
        174 => "Prev".into(),
        189 => "Bri-".into(),
        190 => "Bri+".into(),
        224 => "LCtrl".into(),
        225 => "LShift".into(),
        226 => "LAlt".into(),
        227 => "LSuper".into(),
        228 => "RCtrl".into(),
        229 => "RShift".into(),
        230 => "RAlt".into(),
        231 => "RSuper".into(),
        other => format!("HID({other})"),
    }
}

const Q13_ROWS: usize = 6;
const Q13_COLS: usize = 20;

pub fn format_all_q13_grids(layout: &KeychronLayout) -> String {
    let grids: Vec<Vec<Vec<String>>> = layout
        .keymap
        .iter()
        .map(|layer| {
            let mut grid = vec![vec![String::from("·"); Q13_COLS]; Q13_ROWS];
            for entry in layer {
                if entry.row < Q13_ROWS && entry.col < Q13_COLS {
                    grid[entry.row][entry.col] = decode_qmk_u16(entry.val);
                }
            }
            grid
        })
        .collect();

    let width = grids
        .iter()
        .flatten()
        .flatten()
        .map(|s| s.chars().count())
        .max()
        .unwrap_or(3);

    grids
        .iter()
        .enumerate()
        .map(|(layer_idx, grid)| {
            let rows_str: Vec<String> = grid
                .iter()
                .enumerate()
                .map(|(row_idx, row)| {
                    let left = format_cells(&row[..8], width);
                    let right = format_cells(&row[8..16], width);
                    let numpad = format_cells(&row[16..], width);
                    format!("Row {row_idx}: {left}  ║  {right}  ║  {numpad}")
                })
                .collect();

            format!("=== Layer {layer_idx} ===\n{}", rows_str.join("\n"))
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn format_cells(cells: &[String], width: usize) -> String {
    cells
        .iter()
        .map(|cell| format!("{:^width$}", cell, width = width))
        .collect::<Vec<_>>()
        .join(" │ ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_q13_file() {
        let json = include_str!("../testdata/Keymap-Keychron Q13 Ultra 8K Knob RGB-16-13-10.json");
        let layout = parse_keychron_layout(json).unwrap();

        assert_eq!(layout.keymap.len(), 4);
        assert_eq!(layout.keymap[0].len(), 120); // 6 rows x 20 cols
    }

    #[test]
    fn decodes_q13_u16_keycodes() {
        assert_eq!(decode_qmk_u16(995), "CSG");
        assert_eq!(decode_qmk_u16(994), "MEH");
        assert_eq!(decode_qmk_u16(1846), "MEH+,");
        assert_eq!(decode_qmk_u16(21027), "MO(3)");
        assert_eq!(decode_qmk_u16(30465), "MACRO(1)");
        assert_eq!(decode_qmk_u16(4), "A");
        assert_eq!(decode_qmk_u16(54), ",");
    }

    #[test]
    fn prints_q13_layer_grids() {
        let json = include_str!("../testdata/Keymap-Keychron Q13 Ultra 8K Knob RGB-16-13-10.json");
        let layout = parse_keychron_layout(json).unwrap();
        println!("{}", format_all_q13_grids(&layout));
    }
}
