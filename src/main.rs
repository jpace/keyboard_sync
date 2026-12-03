use roxmltree::{Document, Node};

#[derive(Debug, PartialEq, Eq)]
struct KeyBinding {
    action_id: String,
    strokes: Vec<String>,
}

fn parse_action(node: Node) -> Option<KeyBinding> {
    let id = node.attribute("id")?;

    let strokes = node
        .children()
        .filter(|n| n.has_tag_name("keyboard-shortcut"))
        .filter_map(|shortcut| {
            let first = shortcut.attribute("first-keystroke")?;
            match shortcut.attribute("second-keystroke") {
                Some(second) => Some(format!("{first}, {second}")),
                None => Some(first.to_string()),
            }
        })
        .collect();

    Some(KeyBinding {
        action_id: id.to_string(),
        strokes,
    })
}

fn parse_keymap(xml: &str) -> Result<Vec<KeyBinding>, roxmltree::Error> {
    let doc = Document::parse(xml)?;

    let mut bindings: Vec<KeyBinding> = doc
        .descendants()
        .filter(|n| n.has_tag_name("action"))
        .filter_map(parse_action)
        .collect();

    bindings.sort_by(|a, b| a.action_id.cmp(&b.action_id));
    Ok(bindings)
}

fn format_keymap(bindings: &[KeyBinding]) -> String {
    let max_width = bindings
        .iter()
        .map(|b| b.action_id.len())
        .max()
        .unwrap_or(0);

    bindings
        .iter()
        .map(|b| {
            let keys = if b.strokes.is_empty() {
                String::from("(unbound)")
            } else {
                b.strokes.join(" | ")
            };
            format!("{:<width$}  ->  {}", b.action_id, keys, width = max_width)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

use std::env;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| String::from("IJ JPace C979.xml"));

    let xml = fs::read_to_string(&path)?;
    let bindings = parse_keymap(&xml)?;

    println!("{}", format_keymap(&bindings));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_key_binding() {
        let binding = KeyBinding {
            action_id: String::from("EditorDeleteLine"),
            strokes: vec![String::from("ctrl Y")],
        };

        assert_eq!(binding.action_id, "EditorDeleteLine");
        assert_eq!(binding.strokes.len(), 1);
    }

    #[test]
    fn parses_single_action_node() {
        let xml = r#"
        <action id="com.kiwicom.flipcomma.FlipCommaAction">
          <keyboard-shortcut first-keystroke="ctrl L" second-keystroke="COMMA" />
        </action>
        "#;

        let doc = Document::parse(xml).unwrap();
        let binding = parse_action(doc.root_element()).unwrap();

        assert_eq!(binding.action_id, "com.kiwicom.flipcomma.FlipCommaAction");
        assert_eq!(binding.strokes, vec!["ctrl L, COMMA"]);
    }

    #[test]
    fn parses_and_sorts_full_keymap() {
        let xml = r#"
        <keymap version="1" name="intellij-jpace-c979" parent="$default">
          <action id="EditorDeleteLine">
            <keyboard-shortcut first-keystroke="ctrl Y" />
          </action>
          <action id="CloseContent" />
          <action id="com.kiwicom.flipcomma.FlipCommaAction">
            <keyboard-shortcut first-keystroke="ctrl L" second-keystroke="COMMA" />
          </action>
        </keymap>
        "#;

        let bindings = parse_keymap(xml).unwrap();

        assert_eq!(
            bindings,
            vec![
                KeyBinding {
                    action_id: String::from("CloseContent"),
                    strokes: vec![],
                },
                KeyBinding {
                    action_id: String::from("EditorDeleteLine"),
                    strokes: vec![String::from("ctrl Y")],
                },
                KeyBinding {
                    action_id: String::from("com.kiwicom.flipcomma.FlipCommaAction"),
                    strokes: vec![String::from("ctrl L, COMMA")],
                },
            ]
        );
    }

    #[test]
    fn formats_bindings_into_aligned_table() {
        let bindings = vec![
            KeyBinding {
                action_id: String::from("CloseContent"),
                strokes: vec![],
            },
            KeyBinding {
                action_id: String::from("EditorDeleteLine"),
                strokes: vec![String::from("ctrl Y")],
            },
        ];

        let expected = "\
CloseContent      ->  (unbound)
EditorDeleteLine  ->  ctrl Y";

        assert_eq!(format_keymap(&bindings), expected);
    }
}
