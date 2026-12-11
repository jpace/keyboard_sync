use crate::stroke::Stroke;
use roxmltree::{Document, Node};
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
    let max_width = bindings
        .iter()
        .map(|b| b.action_id.len())
        .max()
        .unwrap_or(0);

    let all_keys: Vec<String> = bindings
        .iter()
        .map(|b| {
            if b.shortcuts.is_empty() {
                String::from("(unbound)")
            } else {
                b.shortcuts
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(" | ")
            }
        }
        )
        .collect::<Vec<_>>();

    let max_width2 = all_keys
        .iter()
        .map(|b| b.len())
        .max()
        .unwrap_or(0);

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
            format!("{:<width$} ->  {}", keys, b.action_id, width = max_width2)
        })
        .collect::<Vec<_>>()
        .join("\n")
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
CloseContent      ->  (unbound)
CustomHyprAction  ->  HYPR + F1
CustomMehAction   ->  MEH + LEFT";

        assert_eq!(format_keymap(&bindings), expected);
    }
}
