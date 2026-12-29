use super::*;
use std::io::Write;
use std::path::Path;
pub fn load(path: &Path) -> Option<Prefs> {
    [path.to_owned(), path.with_extension("bak")]
        .iter()
        .find_map(|p| serde_json::from_slice(&fs::read(p).ok()?).ok())
}
pub fn store(path: &Path, prefs: &Prefs) -> anyhow::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut f = fs::File::create(&temp)?;
    serde_json::to_writer(&mut f, prefs)?;
    f.flush()?;
    f.sync_all()?;
    drop(f);
    if let Ok(old) = fs::read(path)
        && serde_json::from_slice::<Prefs>(&old).is_ok()
    {
        fs::write(path.with_extension("bak"), old)?;
    }
    fs::rename(temp, path)?;
    Ok(())
}
#[test]
fn recovers_last_valid_write() {
    let p = std::env::temp_dir().join(format!("lanqi-test-{}.json", std::process::id()));
    let a = Prefs {
        night: true,
        ..Default::default()
    };
    store(&p, &a).unwrap();
    store(&p, &Prefs::default()).unwrap();
    fs::write(&p, "{").unwrap();
    assert!(load(&p).unwrap().night);
    fs::remove_file(p.with_extension("bak")).unwrap();
    fs::remove_file(p).unwrap();
}
