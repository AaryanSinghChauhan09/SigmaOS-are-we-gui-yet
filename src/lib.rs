// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-are-we-gui-yet: are we gui yet component model.
//!
//! Real implementation: yets, events, validation, deterministic storage.
//! Replaces the placeholder stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Yet {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub id: String,
    pub subject: String,
    pub detail: String,
    pub timestamp: u64,
}

#[derive(Debug)]
pub enum AreWeGuiYetError {
    EmptyYetName,
    DuplicateYet(String),
    EmptyEventSubject,
    Io(std::io::Error),
    CorruptLine(usize),
}

impl fmt::Display for AreWeGuiYetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyYetName => write!(f, "yet name must not be empty"),
            Self::DuplicateYet(id) => write!(f, "duplicate yet {:?}", id),
            Self::EmptyEventSubject => write!(f, "event subject must not be empty"),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for AreWeGuiYetError {}

pub struct AreWeGuiYet {
    pub name: String,
    yets: BTreeMap<String, Yet>,
    events: BTreeMap<String, Event>,
}

impl AreWeGuiYet {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            yets: BTreeMap::new(),
            events: BTreeMap::new(),
        }
    }

    pub fn add_yet(&mut self, item: Yet) -> Result<(), AreWeGuiYetError> {
        if item.name.trim().is_empty() {
            return Err(AreWeGuiYetError::EmptyYetName);
        }
        let id = item.id.clone();
        if self.yets.contains_key(&id) {
            return Err(AreWeGuiYetError::DuplicateYet(id.clone()));
        }
        self.yets.insert(id, item);
        Ok(())
    }

    pub fn yet_count(&self) -> usize {
        self.yets.len()
    }

    pub fn get_yet(&self, id: &str) -> Option<&Yet> {
        self.yets.get(id)
    }

    pub fn add_event(&mut self, event: Event) -> Result<(), AreWeGuiYetError> {
        if event.subject.trim().is_empty() {
            return Err(AreWeGuiYetError::EmptyEventSubject);
        }
        self.events.insert(event.id.clone(), event);
        Ok(())
    }

    pub fn event_count(&self) -> usize {
        self.events.len()
    }

    pub fn get_event(&self, id: &str) -> Option<&Event> {
        self.events.get(id)
    }
    /// Iterate all items in deterministic (id-sorted) order.
    pub fn yets(&self) -> impl Iterator<Item = &Yet> {
        self.yets.values()
    }

    /// Iterate all events in deterministic (id-sorted) order.
    pub fn events(&self) -> impl Iterator<Item = &Event> {
        self.events.values()
    }

    /// Persist items and events to `path` in a tab-separated text format.
    /// Field tabs/newlines are flattened to spaces on write.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for it in self.yets.values() {
            out.push_str(&format!(
                "M\t{}\t{}\t{}\t{}\n",
                flat(&it.id),
                flat(&it.name),
                flat(&it.kind),
                flat(&it.detail)
            ));
        }
        for e in self.events.values() {
            out.push_str(&format!(
                "E\t{}\t{}\t{}\t{}\n",
                flat(&e.id),
                flat(&e.subject),
                flat(&e.detail),
                e.timestamp
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load items and events previously written by `save_to`.
    /// Missing files yield an empty store; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, AreWeGuiYetError> {
        let mut store = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(store),
            Err(e) => return Err(AreWeGuiYetError::Io(e)),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || AreWeGuiYetError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["M", id, name, kind, detail] => {
                    store
                        .add_yet(Yet {
                            id: (*id).into(),
                            name: (*name).into(),
                            kind: (*kind).into(),
                            detail: (*detail).into(),
                        })
                        .map_err(|_| bad())?;
                }
                ["E", id, subject, detail, ts] => {
                    let timestamp = ts.parse::<u64>().map_err(|_| bad())?;
                    store
                        .add_event(Event {
                            id: (*id).into(),
                            subject: (*subject).into(),
                            detail: (*detail).into(),
                            timestamp,
                        })
                        .map_err(|_| bad())?;
                }
                _ => return Err(bad()),
            }
        }
        Ok(store)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_yet(id: &str, name: &str) -> Yet {
        Yet {
            id: id.into(),
            name: name.into(),
            kind: "default".into(),
            detail: String::new(),
        }
    }

    #[test]
    fn test_create() {
        let m = AreWeGuiYet::new("AreWeGuiYet");
        assert_eq!(m.name, "AreWeGuiYet");
        assert_eq!(m.yet_count(), 0);
        assert_eq!(m.event_count(), 0);
    }

    #[test]
    fn test_add_yet() {
        let mut m = AreWeGuiYet::new("AreWeGuiYet");
        m.add_yet(sample_yet("a1", "Alpha")).unwrap();
        assert_eq!(m.yet_count(), 1);
        assert!(m.get_yet("a1").is_some());
    }

    #[test]
    fn test_empty_name_rejected() {
        let mut m = AreWeGuiYet::new("AreWeGuiYet");
        assert!(m.add_yet(sample_yet("x", "   ")).is_err());
    }

    #[test]
    fn test_duplicate_rejected() {
        let mut m = AreWeGuiYet::new("AreWeGuiYet");
        m.add_yet(sample_yet("x", "One")).unwrap();
        assert!(m.add_yet(sample_yet("x", "Two")).is_err());
    }

    #[test]
    fn test_event_validation() {
        let mut m = AreWeGuiYet::new("AreWeGuiYet");
        let bad = Event {
            id: "e1".into(),
            subject: "".into(),
            detail: String::new(),
            timestamp: 0,
        };
        assert!(m.add_event(bad).is_err());
        let good = Event {
            id: "e1".into(),
            subject: "boot".into(),
            detail: String::new(),
            timestamp: 1,
        };
        m.add_event(good).unwrap();
        assert_eq!(m.event_count(), 1);
    }
}
