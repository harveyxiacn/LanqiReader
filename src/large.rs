use anyhow::{Result, ensure};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
};

// Store only page boundaries. Keep the file handle so replacing a file on
// disk cannot silently redirect a running reader to a different document.
pub struct Index {
    file: File,
    offsets: Vec<u64>,
}
impl Index {
    pub fn build(path: &Path) -> Result<Option<Self>> {
        let mut file = File::open(path)?;
        let mut block = vec![0u8; 192 * 1024 + 4];
        let mut carry = 0;
        let mut consumed = 0u64;
        let mut offsets = vec![0];
        loop {
            let read = file.read(&mut block[carry..])?;
            if read == 0 {
                if carry > 0 {
                    return Ok(None);
                }
                break;
            }
            let used = read + carry;
            let valid = match std::str::from_utf8(&block[..used]) {
                Ok(_) => used,
                Err(e) if e.error_len().is_none() => e.valid_up_to(),
                Err(_) => return Ok(None),
            };
            let mut j = 0;
            while j < valid {
                let want = (*offsets.last().unwrap() + 3072 - consumed) as usize;
                if want > valid {
                    break;
                }
                j = want;
                while j < valid && block[j] & 0xc0 == 0x80 {
                    j += 1
                }
                offsets.push(consumed + j as u64);
            }
            consumed += valid as u64;
            carry = used - valid;
            block.copy_within(valid..used, 0);
        }
        if offsets.last() != Some(&consumed) {
            offsets.push(consumed)
        }
        ensure!(offsets.len() > 1, "空文件");
        Ok(Some(Self { file, offsets }))
    }
    pub fn len(&self) -> usize {
        self.offsets.len() - 1
    }
    pub fn page(&self, i: usize) -> Result<String> {
        ensure!(i < self.len(), "超出文档范围");
        let mut f = &self.file;
        f.seek(SeekFrom::Start(self.offsets[i]))?;
        let mut buf = vec![0; (self.offsets[i + 1] - self.offsets[i]) as usize];
        f.read_exact(&mut buf)?;
        Ok(String::from_utf8(buf)?)
    }
}
#[test]
fn large_unicode_roundtrip() {
    let path = std::env::temp_dir().join(format!("lanqi-{}-utf8.txt", std::process::id()));
    let data = "岚🌿abc风".repeat(900_000);
    std::fs::write(&path, &data).unwrap();
    let index = Index::build(&path).unwrap().unwrap();
    let mut offset = 0;
    for i in 0..index.len() {
        let part = index.page(i).unwrap();
        assert_eq!(part, &data[offset..offset + part.len()]);
        offset += part.len()
    }
    assert_eq!(offset, data.len());
    drop(index);
    std::fs::remove_file(path).unwrap()
}
