use crate::stroke::Stroke;
use roxmltree::{Document, Node};
use std::fmt;
use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Shortcut {
    Single(Stroke),
    Chord(Stroke, Stroke),
}

impl fmt::Display for Shortcut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Shortcut::Single(first) => write!(f, "{first}"),
            Shortcut::Chord(first, second) => write!(f, "{first}, {second}"),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct KeyBinding {
    pub action_id: String,
    pub shortcuts: Vec<Shortcut>,
}

impl KeyBinding {
    pub fn format_shortcuts(&self) -> String {
        if self.shortcuts.is_empty() {
            String::from("(unbound)")
        } else {
            self.shortcuts
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" | ")
        }
    }
}

fn parse_action(node: Node) -> Option<KeyBinding> {
    let id = node.attribute("id")?;

    let shortcuts = node
        .children()
        .filter(|n| n.has_tag_name("keyboard-shortcut"))
        .filter_map(|shortcut| {
            let first = Stroke::from_intellij(shortcut.attribute("first-keystroke")?)?;
            match shortcut.attribute("second-keystroke") {
                Some(raw_second) => {
                    let second = Stroke::from_intellij(raw_second)?;
                    Some(Shortcut::Chord(first, second))
                }
                None => Some(Shortcut::Single(first)),
            }
        })
        .collect();

    Some(KeyBinding {
        action_id: id.to_string(),
        shortcuts,
    })
}

pub fn format_grouped(bindings: &[KeyBinding]) -> String {
    let mut chord_groups: BTreeMap<String, Vec<(String, &str)>> = BTreeMap::new();
    let mut singles: Vec<(String, &str)> = Vec::new();

    for binding in bindings {
        if binding.shortcuts.is_empty() {
            singles.push((String::from("(unbound)"), &binding.action_id));
            continue;
        }

        for shortcut in &binding.shortcuts {
            match shortcut {
                Shortcut::Single(stroke) => {
                    singles.push((stroke.to_string(), &binding.action_id));
                }
                Shortcut::Chord(first, second) => {
                    chord_groups
                        .entry(first.to_string())
                        .or_default()
                        .push((second.to_string(), &binding.action_id));
                }
            }
        }
    }

    let mut sections = Vec::new();

    for (prefix, mut entries) in chord_groups {
        entries.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(b.1)));
        let max_second = entries.iter().map(|(k, _)| k.len()).max().unwrap_or(0);

        let lines: Vec<String> = entries
            .iter()
            .map(|(second, action)| format!("  {:<width$}  ->  {}", second, readable_action_id(action), width = max_second))
            .collect();

        sections.push(format!("{prefix}:\n{}", lines.join("\n")));
    }

    if !singles.is_empty() {
        singles.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(b.1)));
        let max_single = singles.iter().map(|(k, _)| k.len()).max().unwrap_or(0);

        let lines: Vec<String> = singles
            .iter()
            .map(|(key, action)| format!("{:<width$}  ->  {}", key, readable_action_id(action), width = max_single))
            .collect();

        sections.push(lines.join("\n"));
    }

    sections.join("\n\n")
}

pub fn parse_keymap(xml: &str) -> Result<Vec<KeyBinding>, roxmltree::Error> {
    let doc = Document::parse(xml)?;

    let mut bindings: Vec<KeyBinding> = doc
        .descendants()
        .filter(|n| n.has_tag_name("action"))
        .filter_map(parse_action)
        .collect();

    bindings.sort_by(|a, b| a.action_id.cmp(&b.action_id));
    Ok(bindings)
}

pub fn apply_options(
    mut bindings: Vec<KeyBinding>,
    hide_unbound: bool,
    sort_by_key: bool,
) -> Vec<KeyBinding> {
    if hide_unbound {
        bindings.retain(|b| !b.shortcuts.is_empty());
    }

    if sort_by_key {
        bindings.sort_by(|a, b| {
            let key_a = a.shortcuts.first().map(ToString::to_string).unwrap_or_default();
            let key_b = b.shortcuts.first().map(ToString::to_string).unwrap_or_default();
            key_a.cmp(&key_b).then_with(|| a.action_id.cmp(&b.action_id))
        });
    }

    bindings
}

pub fn format_keymap(bindings: &[KeyBinding]) -> String {
    let all_keys: Vec<String> = bindings.iter().map(|b| b.format_shortcuts()).collect();
    let max_width = all_keys.iter().map(|b| b.len()).max().unwrap_or(0);
    bindings
        .iter()
        .map(|b| {
            let keys = if b.shortcuts.is_empty() {
                String::from("(unbound)")
            } else {
                b.shortcuts
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(" | ")
            };
            format!("{:<width$} ->  {}", keys, b.action_id, width = max_width)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn humanize_action_id(id: &str) -> String {
    // Strip plugin package prefixes like "com.kiwicom.flipcomma.FlipCommaAction" -> "FlipCommaAction"
    let short_name = id.rsplit('.').next().unwrap_or(id);

    let mut out = String::with_capacity(short_name.len() + 8);
    let mut prev_was_lower = false;

    for ch in short_name.chars() {
        if prev_was_lower && ch.is_uppercase() {
            out.push(' ');
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
        } else {
            out.push(ch);
        }
        prev_was_lower = ch.is_lowercase();
    }

    out
}

fn readable_action_id(id: &str) -> String {
    // Strip plugin package prefixes like "com.kiwicom.flipcomma.FlipCommaAction" -> "FlipCommaAction"
    let mut out = String::with_capacity(id.len() + 8);
    let mut prev_was_lower = false;

    for ch in id.chars() {
        if prev_was_lower && ch.is_uppercase() {
            out.push(' ');
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
        } else if ch == '.' {
            out.push_str(" - ");
        } else {
            out.push(ch);
        }
        prev_was_lower = ch.is_lowercase();
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_single_action_node_with_chord() {
        let xml = r#"
        <action id="com.kiwicom.flipcomma.FlipCommaAction">
          <keyboard-shortcut first-keystroke="ctrl L" second-keystroke="COMMA" />
        </action>
        "#;

        let doc = Document::parse(xml).unwrap();
        let binding = parse_action(doc.root_element()).unwrap();

        assert_eq!(binding.action_id, "com.kiwicom.flipcomma.FlipCommaAction");
        assert_eq!(
            binding.shortcuts,
            vec![Shortcut::Chord(
                Stroke::from_intellij("ctrl L").unwrap(),
                Stroke::from_intellij("COMMA").unwrap(),
            )]
        );
    }

    #[test]
    fn formats_hypr_and_meh_in_aligned_table() {
        let xml = r#"
        <keymap version="1" name="intellij-jpace-c979" parent="$default">
          <action id="CloseContent" />
          <action id="CustomHyprAction">
            <keyboard-shortcut first-keystroke="ctrl alt shift meta F1" />
          </action>
          <action id="CustomMehAction">
            <keyboard-shortcut first-keystroke="ctrl alt shift LEFT" />
          </action>
        </keymap>
        "#;

        let bindings = parse_keymap(xml).unwrap();
        let expected = "\
(unbound)  ->  CloseContent
HYPR + F1  ->  CustomHyprAction
MEH + LEFT ->  CustomMehAction";

        assert_eq!(format_keymap(&bindings), expected);
    }

    #[test]
    fn groups_chords_under_prefix_header() {
        let xml = r#"
        <keymap version="1" name="test" parent="$default">
          <action id="RunClass">
            <keyboard-shortcut first-keystroke="ctrl alt meta l" second-keystroke="t" />
          </action>
          <action id="DebugClass">
            <keyboard-shortcut first-keystroke="ctrl alt meta l" second-keystroke="d" />
          </action>
          <action id="EditorDeleteLine">
            <keyboard-shortcut first-keystroke="ctrl Y" />
          </action>LL
        </keymap>
        "#;

        let bindings = parse_keymap(xml).unwrap();
        let output = format_grouped(&bindings);

        println!("output:   {output}");

        assert!(output.contains("Ctrl + Alt + Meta + l:\n  d  ->  Debug class\n  t  ->  Run class"));
        assert!(output.contains("Ctrl + Y  ->  Editor delete line"));
    }

    #[test]
    fn humanizes_camel_case_action_ids() {
        assert_eq!(
            humanize_action_id("EditorDeleteToWordStart"),
            "Editor delete to word start"
        );
        assert_eq!(
            humanize_action_id("com.kiwicom.flipcomma.FlipCommaAction"),
            "Flip comma action"
        );
    }

    #[test]
    fn readable_action_ids() {
        assert_eq!(
            readable_action_id("EditorDeleteToWordStart"),
            "Editor delete to word start"
        );
        assert_eq!(
            readable_action_id("com.kiwicom.flipcomma.FlipCommaAction"),
            "com - kiwicom - flipcomma - Flip comma action"
        );
    }
}
