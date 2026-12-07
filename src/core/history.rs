use std::path::PathBuf;

#[derive(Clone, Debug)]
pub enum ActionKind {
    Moved { to_dir: PathBuf },
    Kept,
}

#[derive(Clone, Debug)]
pub struct HistoryEntry {
    /// Chemin du fichier avant l'action.
    pub before: PathBuf,
    /// Chemin du fichier après l'action (identique à `before` pour un « garder »).
    pub after: PathBuf,
    pub kind: ActionKind,
}

impl HistoryEntry {
    pub fn moved(before: PathBuf, after: PathBuf, to_dir: PathBuf) -> Self {
        Self {
            before,
            after,
            kind: ActionKind::Moved { to_dir },
        }
    }

    pub fn kept(path: PathBuf) -> Self {
        Self {
            before: path.clone(),
            after: path,
            kind: ActionKind::Kept,
        }
    }
}

#[derive(Default)]
pub struct History {
    stack: Vec<HistoryEntry>,
}

impl History {
    const MAX_ENTRIES: usize = 2000;

    pub fn push(&mut self, entry: HistoryEntry) {
        if self.stack.len() >= Self::MAX_ENTRIES {
            self.stack.remove(0);
        }
        self.stack.push(entry);
    }

    pub fn pop(&mut self) -> Option<HistoryEntry> {
        self.stack.pop()
    }

    pub fn can_undo(&self) -> bool {
        !self.stack.is_empty()
    }

    pub fn clear(&mut self) {
        self.stack.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_is_lifo() {
        let mut history = History::default();
        assert!(!history.can_undo());

        history.push(HistoryEntry::kept(PathBuf::from("a.txt")));
        history.push(HistoryEntry::kept(PathBuf::from("b.txt")));

        assert!(history.can_undo());
        assert_eq!(history.pop().unwrap().before, PathBuf::from("b.txt"));
        assert_eq!(history.pop().unwrap().before, PathBuf::from("a.txt"));
        assert!(!history.can_undo());
    }
}
