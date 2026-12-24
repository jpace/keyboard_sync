pub fn translate_qmk(raw: &str) -> String {
    let mut code = raw.trim();
    let mut ctrl = false;
    let mut shift = false;
    let mut alt = false;
    let mut super_key = false;

    while let Some((wrapper, inner)) = split_wrapper(code) {
        match wrapper {
            "HYPR" => {
                ctrl = true;
                shift = true;
                alt = true;
                super_key = true;
            }
            "MEH" => {
                ctrl = true;
                shift = true;
                alt = true;
            }
            "C" | "LCTL" | "RCTL" => ctrl = true,
            "S" | "LSFT" | "RSFT" => shift = true,
            "A" | "LALT" | "RALT" => alt = true,
            "G" | "LGUI" | "RGUI" => super_key = true,
            other => return format!("{other}({inner})"), // MO(3), MACRO(1), CUSTOM(64)
        }
        code = inner;
    }

    let mod_prefix = format_modifiers(ctrl, shift, alt, super_key);
    println!("mod_prefix: {mod_prefix}");

    let base = translate_basic_keycode(code);

    match (mod_prefix.is_empty(), base.as_str()) {
        (true, _) => base,
        (false, "∅") => mod_prefix,
        (false, _) => format!("{mod_prefix}+{base}"),
    }
}


fn format_modifiers(ctrl: bool, shift: bool, alt: bool, super_key: bool) -> String {
    match (ctrl, shift, alt, super_key) {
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
    }
}

fn split_wrapper(code: &str) -> Option<(&str, &str)> {
    let open = code.find('(')?;
    let close = code.strip_suffix(')')?;
    let wrapper = &code[..open];
    let inner = &close[open + 1..];
    println!("wrapper: {wrapper}");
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

        // Special states
        "KC_TRNS" => "▽".into(),
        "KC_NO" => "∅".into(),

        // System & Lock keys
        "KC_PSCR" => "PrtSc".into(),
        "KC_SLCK" => "ScrLk".into(),
        "KC_PAUS" => "Pause".into(),

        // Media & Brightness
        "KC_MUTE" => "Mute".into(),
        "KC_VOLD" => "Vol-".into(),
        "KC_VOLU" => "Vol+".into(),
        "KC_MPLY" => "Play".into(),
        "KC_MPRV" => "Prev".into(),
        "KC_MNXT" => "Next".into(),
        "KC_BRID" => "Bri-".into(),
        "KC_BRIU" => "Bri+".into(),
        "KC_MCTL" => "Mission".into(),
        "KC_LPAD" => "Launch".into(),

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
        assert_eq!(translate_qmk("C(S(G(KC_NO)))"), "CSG");
        assert_eq!(translate_qmk("HYPR(KC_NO)"), "HYPR");
        assert_eq!(translate_qmk("MEH(KC_COMM)"), "MEH+,");
        assert_eq!(translate_qmk("G(KC_TAB)"), "G+Tab");
        assert_eq!(translate_qmk("MO(3)"), "MO(3)");
        assert_eq!(translate_qmk("KC_P7"), "Num7");
    }

    #[test]
    fn translates_compact_modifiers_and_system_keys() {
        assert_eq!(translate_qmk("C(S(G(KC_NO)))"), "CSG");
        assert_eq!(translate_qmk("HYPR(KC_NO)"), "HYPR");
        assert_eq!(translate_qmk("MEH(KC_COMM)"), "MEH+,");
        assert_eq!(translate_qmk("G(KC_TAB)"), "G+Tab");
        assert_eq!(translate_qmk("KC_PSCR"), "PrtSc");
        assert_eq!(translate_qmk("KC_MUTE"), "Mute");
    }
}
