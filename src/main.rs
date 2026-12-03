#[derive(Debug, PartialEq, Eq)]
struct KeyBinding {
    action_id: String,
    strokes: Vec<String>,
}

fn main() {
    println!("kbd_sync ready");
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
}
