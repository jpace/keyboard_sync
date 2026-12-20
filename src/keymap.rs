use crate::stroke::Stroke;
use roxmltree::{Document, Node};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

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
            .map(|(second, action)| {
                format!(
                    "  {:<width$}  ->  {}",
                    second,
                    readable_action_id(action),
                    width = max_second
                )
            })
            .collect();

        sections.push(format!("{prefix}:\n{}", lines.join("\n")));
    }

    if !singles.is_empty() {
        singles.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(b.1)));
        let max_single = singles.iter().map(|(k, _)| k.len()).max().unwrap_or(0);

        let lines: Vec<String> = singles
            .iter()
            .map(|(key, action)| {
                format!(
                    "{:<width$}  ->  {}",
                    key,
                    readable_action_id(action),
                    width = max_single
                )
            })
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
            let key_a = a
                .shortcuts
                .first()
                .map(ToString::to_string)
                .unwrap_or_default();
            let key_b = b
                .shortcuts
                .first()
                .map(ToString::to_string)
                .unwrap_or_default();
            key_a
                .cmp(&key_b)
                .then_with(|| a.action_id.cmp(&b.action_id))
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

#[derive(Debug, PartialEq, Eq, Clone, Serialize, Deserialize)]
pub struct KeymapMeta {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

#[derive(Debug, PartialEq, Eq, Clone, Default, Serialize, Deserialize)]
pub struct UnboundSection {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<String>,
}

#[derive(Debug, PartialEq, Eq, Clone, Serialize, Deserialize)]
pub struct KeymapDoc {
    pub meta: KeymapMeta,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub chords: BTreeMap<String, BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub singles: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "UnboundSection::is_empty")]
    pub unbound: UnboundSection,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub mouse_bindings: BTreeMap<String, Vec<String>>,
}

impl UnboundSection {
    pub fn is_empty(&self) -> bool {
        self.actions.is_empty()
    }
}

pub fn parse_keymap_doc(xml: &str) -> Result<KeymapDoc, roxmltree::Error> {
    let doc = Document::parse(xml)?;
    let root = doc.root_element();

    let meta = KeymapMeta {
        name: root.attribute("name").unwrap_or("custom").to_string(),
        parent: root.attribute("parent").map(ToString::to_string),
        version: root.attribute("version").map(ToString::to_string),
    };

    let mut chords: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    let mut singles: BTreeMap<String, String> = BTreeMap::new();
    let mut unbound_actions: Vec<String> = Vec::new();
    let mut mouse_bindings: BTreeMap<String, Vec<String>> = BTreeMap::new();

    for node in doc.descendants().filter(|n| n.has_tag_name("action")) {
        let Some(binding) = parse_action(node) else {
            continue;
        };

        let mouse: Vec<String> = node
            .children()
            .filter(|n| n.has_tag_name("mouse-shortcut"))
            .filter_map(|m| m.attribute("keystroke").map(ToString::to_string))
            .collect();
        if !mouse.is_empty() {
            mouse_bindings.insert(binding.action_id.clone(), mouse);
        }

        if binding.shortcuts.is_empty() {
            if mouse_bindings.get(&binding.action_id).is_none() {
                unbound_actions.push(binding.action_id);
            }
            continue;
        }

        for shortcut in binding.shortcuts {
            match shortcut {
                Shortcut::Single(first) => {
                    singles.insert(first.to_string(), binding.action_id.clone());
                }
                Shortcut::Chord(first, second) => {
                    chords
                        .entry(first.to_string())
                        .or_default()
                        .insert(second.to_string(), binding.action_id.clone());
                }
            }
        }
    }

    unbound_actions.sort();
    unbound_actions.dedup();

    Ok(KeymapDoc {
        meta,
        chords,
        singles,
        unbound: UnboundSection {
            actions: unbound_actions,
        },
        mouse_bindings,
    })
}

impl Shortcut {
    pub fn from_display(display: &str) -> Option<Self> {
        let strokes: Vec<&str> = display.split(',').map(str::trim).collect();
        match strokes.as_slice() {
            [first] => Some(Shortcut::Single(Stroke::from_display(first)?)),
            [first, second] => Some(Shortcut::Chord(
                Stroke::from_display(first)?,
                Stroke::from_display(second)?,
            )),
            _ => None,
        }
    }
}

fn escape_xml_attr(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

impl KeymapDoc {
    pub fn to_toml(&self) -> Result<String, toml::ser::Error> {
        toml::to_string_pretty(self)
    }

    pub fn from_toml(toml_str: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(toml_str)
    }

    pub fn to_xml(&self) -> Result<String, String> {
        let mut attrs = Vec::new();
        if let Some(version) = &self.meta.version {
            attrs.push(format!(r#"version="{}""#, escape_xml_attr(version)));
        }
        attrs.push(format!(r#"name="{}""#, escape_xml_attr(&self.meta.name)));
        if let Some(parent) = &self.meta.parent {
            attrs.push(format!(r#"parent="{}""#, escape_xml_attr(parent)));
        }

        let mut actions: BTreeMap<String, Vec<Shortcut>> = BTreeMap::new();

        for action_id in &self.unbound.actions {
            actions.entry(action_id.clone()).or_default();
        }

        for (stroke_str, action_id) in &self.singles {
            let stroke = Stroke::from_display(stroke_str)
                .ok_or_else(|| format!("Invalid single stroke '{stroke_str}' for '{action_id}'"))?;
            actions
                .entry(action_id.clone())
                .or_default()
                .push(Shortcut::Single(stroke));
        }

        for (prefix_str, group) in &self.chords {
            let first = Stroke::from_display(prefix_str)
                .ok_or_else(|| format!("Invalid prefix stroke '{prefix_str}'"))?;
            for (second_str, action_id) in group {
                let second = Stroke::from_display(second_str).ok_or_else(|| {
                    format!("Invalid second stroke '{second_str}' in prefix '{prefix_str}'")
                })?;
                actions
                    .entry(action_id.clone())
                    .or_default()
                    .push(Shortcut::Chord(first.clone(), second));
            }
        }

        for id in self.mouse_bindings.keys() {
            actions.entry(id.clone()).or_default();
        }

        let mut lines = vec![format!("<keymap {}>", attrs.join(" "))];

        for (id, shortcuts) in &actions {
            let mouse = self
                .mouse_bindings
                .get(id)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let escaped_id = escape_xml_attr(id);

            if shortcuts.is_empty() && mouse.is_empty() {
                lines.push(format!(r#"  <action id="{escaped_id}" />"#));
                continue;
            }

            lines.push(format!(r#"  <action id="{escaped_id}">"#));

            for shortcut in shortcuts {
                match shortcut {
                    Shortcut::Single(first) => {
                        lines.push(format!(
                            r#"    <keyboard-shortcut first-keystroke="{}" />"#,
                            escape_xml_attr(&first.to_intellij())
                        ));
                    }
                    Shortcut::Chord(first, second) => {
                        lines.push(format!(
                                r#"    <keyboard-shortcut first-keystroke="{}" second-keystroke="{}" />"#,
                                escape_xml_attr(&first.to_intellij()),
                                escape_xml_attr(&second.to_intellij())
                            ));
                    }
                }
            }

            for mouse_stroke in mouse {
                lines.push(format!(
                    r#"    <mouse-shortcut keystroke="{}" />"#,
                    escape_xml_attr(mouse_stroke)
                ));
            }

            lines.push(String::from("  </action>"));
        }

        lines.push(String::from("</keymap>"));
        Ok(lines.join("\n"))
    }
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

        assert!(
            output.contains("Ctrl + Alt + Meta + l:\n  d  ->  Debug class\n  t  ->  Run class")
        );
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

    #[test]
    fn converts_xml_to_toml() {
        let xml = r#"
        <keymap version="1" name="intellij-jpace-c979" parent="$default">
          <action id="CloseContent" />
          <action id="EditorDeleteLine">
            <keyboard-shortcut first-keystroke="ctrl Y" />
          </action>
          <action id="com.kiwicom.flipcomma.FlipCommaAction">
            <keyboard-shortcut first-keystroke="ctrl L" second-keystroke="COMMA" />
          </action>
        </keymap>
        "#;

        let doc = parse_keymap_doc(xml).unwrap();
        let toml_out = doc.to_toml().unwrap();
        println!("{toml_out}");

        let round_tripped = KeymapDoc::from_toml(&toml_out).unwrap();
        assert_eq!(doc, round_tripped);
    }

    #[test]
    fn lossless_xml_toml_xml_round_trip() {
        let original_xml = r#"
        <keymap version="1" name="intellij-jpace-c979" parent="$default">
          <action id="CloseContent" />
          <action id="EditorDeleteLine">
            <keyboard-shortcut first-keystroke="ctrl Y" />
          </action>
          <action id="CustomHyprAction">
            <keyboard-shortcut first-keystroke="ctrl alt shift meta F1" />
          </action>
          <action id="com.kiwicom.flipcomma.FlipCommaAction">
            <keyboard-shortcut first-keystroke="ctrl L" second-keystroke="COMMA" />
          </action>
        </keymap>
        "#;

        let doc1 = parse_keymap_doc(original_xml).unwrap();
        let toml_text = doc1.to_toml().unwrap();
        let doc2 = KeymapDoc::from_toml(&toml_text).unwrap();
        let regenerated_xml = doc2.to_xml().unwrap();
        let doc3 = parse_keymap_doc(&regenerated_xml).unwrap();

        assert_eq!(doc1, doc3);
    }
}
