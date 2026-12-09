use std::collections::HashSet;
use std::fmt;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Stroke {
    ctrl: bool,
    alt: bool,
    shift: bool,
    meta: bool,
    key: String,
}

impl Stroke {
    pub fn from_intellij(raw: &str) -> Option<Self> {
        let tokens: Vec<&str> = raw.split_whitespace().collect();
        let (&key, modifiers) = tokens.split_last()?;

        let mods: HashSet<&str> = modifiers.iter().copied().collect();

        Some(Self {
            ctrl: mods.contains("ctrl"),
            alt: mods.contains("alt"),
            shift: mods.contains("shift"),
            meta: mods.contains("meta"),
            key: key.to_string(),
        })
    }

    pub fn is_hypr(&self) -> bool {
        self.ctrl && self.alt && self.shift && self.meta
    }

    pub fn is_meh(&self) -> bool {
        self.ctrl && self.alt && self.shift && !self.meta
    }

    pub fn is_lcsg(&self) -> bool {
        self.ctrl && !self.alt && self.shift && self.meta
    }

    pub fn is_lcg(&self) -> bool {
        self.ctrl && !self.alt && !self.shift && self.meta
    }
}

impl fmt::Display for Stroke {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut parts = Vec::new();

        if self.is_hypr() {
            parts.push("HYPR");
        } else if self.is_meh() {
            parts.push("MEH");
        } else if self.is_lcsg() {
            parts.push("CSG");
        } else if self.is_lcg() {
            parts.push("CG");
        } else {
            if self.ctrl {
                parts.push("Ctrl");
            }
            if self.alt {
                parts.push("Alt");
            }
            if self.shift {
                parts.push("Shift");
            }
            if self.meta {
                parts.push("Meta");
            }
        }

        parts.push(&self.key);
        write!(f, "{}", parts.join(" + "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_displays_hypr() {
        let stroke = Stroke::from_intellij("shift meta alt ctrl F1").unwrap();
        assert!(stroke.is_hypr());
        assert!(!stroke.is_meh());
        assert_eq!(stroke.to_string(), "HYPR + F1");
    }

    #[test]
    fn parses_and_displays_meh() {
        let stroke = Stroke::from_intellij("ctrl alt shift LEFT").unwrap();
        assert!(stroke.is_meh());
        assert!(!stroke.is_hypr());
        assert_eq!(stroke.to_string(), "MEH + LEFT");
    }

    #[test]
    fn parses_and_displays_standard_shortcuts() {
        let chord = Stroke::from_intellij("ctrl L").unwrap();
        let plain = Stroke::from_intellij("COMMA").unwrap();

        assert_eq!(chord.to_string(), "Ctrl + L");
        assert_eq!(plain.to_string(), "COMMA");
    }

    #[test]
    fn returns_none_on_empty_input() {
        assert_eq!(Stroke::from_intellij("   "), None);
    }
}
