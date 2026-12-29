use super::*;
use std::path::Path;
#[derive(Debug, Clone, Copy)]
pub enum Operation {
    Import,
    Export,
    Sync,
}
pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

impl Prefs {
    pub fn relocate(&mut self, root: &Path) {
        if let Some(old) = self.base.replace(root.to_owned())
            && old != root
        {
            let rebase = |p: PathBuf| match p.strip_prefix(&old) {
                Ok(tail) => root.join(tail),
                Err(_) => p,
            };
            self.shelf = std::mem::take(&mut self.shelf)
                .into_iter()
                .map(|(p, v)| (rebase(p), v))
                .collect();
            self.notes = std::mem::take(&mut self.notes)
                .into_iter()
                .map(|(p, v)| (rebase(p), v))
                .collect();
            for (p, _) in &mut self.recent {
                *p = rebase(p.clone())
            }
        }
    }
    fn merge(&mut self, mut other: Prefs) {
        if let Some(base) = &self.base {
            other.relocate(base)
        }
        for (p, entry) in other.shelf {
            if let Some(local) = self.shelf.get(&p)
                && local.changed >= entry.changed
            {
                continue;
            }
            if let Some(v) = self.recent.iter_mut().find(|v| v.0 == p) {
                v.1 = entry.page
            }
            self.shelf.insert(p, entry);
        }
        for (p, notes) in other.notes {
            let local = self.notes.entry(p).or_default();
            for n in notes {
                if !local.contains(&n) {
                    local.push(n)
                }
            }
            local.sort_by_key(|n| n.page)
        }
    }
}
fn transfer(p: &Path, op: Operation, mut state: Prefs) -> anyhow::Result<Prefs> {
    if matches!(op, Operation::Import | Operation::Sync) && p.try_exists()? {
        let other: Prefs = serde_json::from_slice(&fs::read(p)?)?;
        state.merge(other)
    }
    match op {
        Operation::Export => fs::write(p, serde_json::to_vec_pretty(&state)?)?,
        Operation::Sync => storage::store(p, &state)?,
        _ => {}
    }
    Ok(state)
}
pub fn start(op: Operation, state: Prefs) -> Task<Msg> {
    Task::perform(
        async move {
            let dialog = rfd::AsyncFileDialog::new();
            let path = match op {
                Operation::Import => dialog
                    .add_filter("岚栖数据", &["json"])
                    .pick_file()
                    .await
                    .map(|f| f.path().to_owned()),
                Operation::Export => dialog
                    .set_file_name("lanqi-backup.json")
                    .save_file()
                    .await
                    .map(|f| f.path().to_owned()),
                Operation::Sync => dialog
                    .pick_folder()
                    .await
                    .map(|f| f.path().join("lanqi-sync.json")),
            };
            let Some(p) = path else { return Ok(None) };
            tokio::task::spawn_blocking(move || transfer(&p, op, state))
                .await
                .map_err(|e| e.to_string())?
                .map(|s| Some(Box::new(s)))
                .map_err(|e| e.to_string())
        },
        Msg::Transferred,
    )
}
#[test]
fn merge_and_relocate() {
    let mut a = Prefs::default();
    a.relocate(Path::new("D:/Lanqi"));
    let mut b = Prefs::default();
    b.relocate(Path::new("E:/Books"));
    let p = PathBuf::from("E:/Books/a.txt");
    b.shelf.insert(
        p.clone(),
        library::Entry {
            page: 6,
            changed: 2,
            ..Default::default()
        },
    );
    b.notes.insert(
        p,
        vec![notes::Note {
            page: 2,
            quote: "山".into(),
            memo: "雾".into(),
        }],
    );
    a.merge(b.clone());
    a.merge(b);
    let p = PathBuf::from("D:/Lanqi/a.txt");
    assert_eq!(a.shelf[&p].page, 6);
    assert_eq!(a.notes[&p].len(), 1);
}
