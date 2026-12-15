pub fn translate_qmk(raw: &str) -> String {
    let code = raw.trim();

    if code == "KC_TRNS" {
        return String::from("▽");
    }
    if code == "KC_NO" {
        return String::from("∅");
    }

    // Handle nested modifier wrappers like HYPR(...), MEH(...), C(...), S(...), A(...), G(...)
    if let Some((wrapper, inner)) = split_wrapper(code) {
        let translated_inner = translate_qmk(inner);
        let prefix = match wrapper {
            "HYPR" => "HYPR",
            "MEH" => "MEH",
            "C" | "LCTL" | "RCTL" => "Ctrl",
            "S" | "LSFT" | "RSFT" => "Shift",
            "A" | "LALT" | "RALT" => "Alt",
            "G" | "LGUI" | "RGUI" => "Super",
            other => return format!("{other}({inner})"), // e.g., MO(3), MACRO(1), CUSTOM(64)
        };

        return if translated_inner == "∅" {
            prefix.to_string()
        } else {
            format!("{prefix} + {translated_inner}")
        };
    }

    translate_basic_keycode(code)
}

fn split_wrapper(code: &str) -> Option<(&str, &str)> {
    let open = code.find('(')?;
    let close = code.strip_suffix(')')?;
    let wrapper = &code[..open];
    let inner = &close[open + 1..];
    Some((wrapper, inner))
}

fn translate_basic_keycode(code: &str) -> String {
    if let Some(rest) = code.strip_prefix("KC_") {
        if rest.len() == 1 || rest.starts_with('F') {
            return rest.to_string(); // "KC_A" -> "A", "KC_F12" -> "F12"
        }
        if let Some(digit) = rest.strip_prefix('P') {
            if digit.len() == 1 && digit.chars().all(|c| c.is_ascii_digit()) {
                return format!("Num{digit}"); // "KC_P7" -> "Num7"
            }
        }
    }

    match code {
        // Punctuation
        "KC_COMM" => ",".into(),
        "KC_DOT" => ".".into(),
        "KC_SLSH" => "/".into(),
        "KC_SCLN" => ";".into(),
        "KC_QUOT" => "'".into(),
        "KC_LBRC" => "[".into(),
        "KC_RBRC" => "]".into(),
        "KC_BSLS" => "\\".into(),
        "KC_MINS" => "-".into(),
        "KC_EQL" => "=".into(),
        "KC_GRV" => "`".into(),

        // Whitespace & Editing
        "KC_ESC" => "Esc".into(),
        "KC_TAB" => "Tab".into(),
        "KC_CAPS" => "CapsLock".into(),
        "KC_SPC" => "Space".into(),
        "KC_ENT" => "Enter".into(),
        "KC_BSPC" => "Bksp".into(),
        "KC_INS" => "Ins".into(),
        "KC_DEL" => "Del".into(),
        "KC_HOME" => "Home".into(),
        "KC_END" => "End".into(),
        "KC_PGUP" => "PgUp".into(),
        "KC_PGDN" => "PgDn".into(),

        // Arrows
        "KC_UP" => "Up".into(),
        "KC_DOWN" => "Down".into(),
        "KC_LEFT" => "Left".into(),
        "KC_RGHT" => "Right".into(),

        // Modifiers
        "KC_LCTL" => "LCtrl".into(),
        "KC_RCTL" => "RCtrl".into(),
        "KC_LSFT" => "LShift".into(),
        "KC_RSFT" => "RShift".into(),
        "KC_LALT" => "LAlt".into(),
        "KC_RALT" => "RAlt".into(),
        "KC_LGUI" => "LSuper".into(),
        "KC_RGUI" => "RSuper".into(),

        // Numpad
        "KC_NLCK" => "NumLock".into(),
        "KC_PSLS" => "Num/".into(),
        "KC_PAST" => "Num*".into(),
        "KC_PMNS" => "Num-".into(),
        "KC_PPLS" => "Num+".into(),
        "KC_PENT" => "NumEnter".into(),
        "KC_PDOT" => "Num.".into(),
        _ if code.len() == 5 && code.starts_with("KC_P") => format!("Num{}", &code[4..]),

        // Function keys (KC_F1..KC_F12 -> F1..F12)
        _ if code.starts_with("KC_F") => code[3..].to_string(),

        // Fallback: keep lighting/media codes (RGB_TOG, RM_NEXT, KC_MUTE) intact
        other => other.to_string(),
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_nested_modifiers_and_punctuation() {
        assert_eq!(translate_qmk("C(S(G(KC_NO)))"), "Ctrl + Shift + Super");
        assert_eq!(translate_qmk("HYPR(KC_NO)"), "HYPR");
        assert_eq!(translate_qmk("MEH(KC_COMM)"), "MEH + ,");
        assert_eq!(translate_qmk("G(KC_TAB)"), "Super + Tab");
        assert_eq!(translate_qmk("MO(3)"), "MO(3)");
        assert_eq!(translate_qmk("KC_P7"), "Num7");
    }
}
