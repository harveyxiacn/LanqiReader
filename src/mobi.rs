use anyhow::{Context, Result, bail, ensure};

fn word(data: &[u8], i: usize) -> Result<usize> {
    Ok(u16::from_be_bytes(data.get(i..i + 2).context("记录头不完整")?.try_into()?) as usize)
}
fn long(data: &[u8], i: usize) -> Result<usize> {
    Ok(u32::from_be_bytes(data.get(i..i + 4).context("记录头不完整")?.try_into()?) as usize)
}

// Back references are relative to the current PalmDOC record and may overlap.
fn expand(data: &[u8], out: &mut Vec<u8>, limit: usize) -> Result<()> {
    let start = out.len();
    let mut bytes = data.iter().copied();
    while let Some(b) = bytes.next() {
        match b {
            1..=8 => {
                for _ in 0..b {
                    out.push(bytes.next().context("字面量不完整")?)
                }
            }
            0x80..=0xbf => {
                let pair = ((b as usize & 63) << 8) | bytes.next().context("引用不完整")? as usize;
                let offset = pair >> 3;
                ensure!(
                    offset > 0 && offset <= out.len() - start,
                    "无效的 PalmDOC 引用"
                );
                for _ in 0..(pair & 7) + 3 {
                    out.push(out[out.len() - offset])
                }
            }
            0xc0..=255 => out.extend([b' ', b ^ 0x80]),
            _ => out.push(b),
        }
        ensure!(out.len() <= limit, "解压长度异常");
    }
    Ok(())
}

fn strip(mut data: &[u8], flags: usize) -> Result<&[u8]> {
    for _ in 0..(flags >> 1).count_ones() {
        let mut size = 0;
        for (i, b) in data.iter().rev().take(4).enumerate() {
            size |= ((*b & 127) as usize) << (7 * i);
            if b & 128 != 0 {
                break;
            }
        }
        ensure!(size > 0 && size <= data.len(), "附加数据长度异常");
        data = &data[..data.len() - size];
    }
    if flags & 1 != 0 {
        let n = 1 + (*data.last().context("空记录")? & 3) as usize;
        ensure!(n <= data.len(), "跨记录字符异常");
        data = &data[..data.len() - n];
    }
    Ok(data)
}
pub fn read(data: &[u8]) -> Result<String> {
    ensure!(data.get(60..68) == Some(b"BOOKMOBI"), "无效的 MOBI 文件");
    let count = word(data, 76)?;
    let record = |i: usize| -> Result<&[u8]> {
        ensure!(i < count, "记录不存在");
        let a = long(data, 78 + 8 * i)?;
        let b = if i + 1 < count {
            long(data, 86 + 8 * i)?
        } else {
            data.len()
        };
        data.get(a..b).context("MOBI 记录越界")
    };
    let h = record(0)?;
    ensure!(h.get(16..20) == Some(b"MOBI"), "缺少 MOBI 头");
    ensure!(word(h, 12)? == 0, "暂不支持加密书籍");
    let compression = word(h, 0)?;
    let len = long(h, 4)?;
    let records = word(h, 8)?;
    ensure!(
        records < count && len <= 128 * 1024 * 1024,
        "正文长度异常或超过 128 MiB"
    );
    let flags = if long(h, 20)? >= 228 {
        word(h, 242)?
    } else {
        0
    };
    let mut out = vec![];
    for i in 1..=records {
        let part = strip(record(i)?, flags)?;
        match compression {
            1 => {
                ensure!(part.len() <= len + 4096 - out.len(), "记录过长");
                out.extend_from_slice(part)
            }
            2 => expand(part, &mut out, len + 4096)?,
            _ => bail!("暂不支持该 MOBI 压缩方式"),
        }
    }
    ensure!(out.len() >= len, "正文不完整");
    out.truncate(len);
    // KF8 can append CSS and SVG flows. FDST describes the main HTML range.
    if long(h, 36)? == 8 && h.len() >= 196 {
        let index = long(h, 192)?;
        if index > records && index < count {
            let fdst = record(index)?;
            if fdst.starts_with(b"FDST") {
                let start = long(fdst, 12)?;
                let end = long(fdst, 16)?;
                out = out.get(start..end).context("KF8 数据流越界")?.to_vec();
            }
        }
    }
    match long(h, 28)? {
        65001 => Ok(String::from_utf8(out)?),
        1252 => Ok(encoding_rs::WINDOWS_1252.decode(&out).0.into_owned()),
        _ => bail!("暂不支持该 MOBI 编码"),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn palmdoc() {
        let mut v = vec![];
        expand(&[97, 98, 0x80, 0x11, 0xc1], &mut v, 8).unwrap();
        assert_eq!(v, b"ababab A");
        assert!(expand(&[0x80, 8], &mut v, 20).is_err())
    }
    #[test]
    fn truncated() {
        let data = include_bytes!("../tests/fixtures/sample.mobi");
        for n in 0..data.len() {
            assert!(read(&data[..n]).is_err())
        }
    }
}
