use crate::pdf;
use anyhow::{Result, bail, ensure};
use scraper::{Html, Node};
use std::{fs, path::Path};
use windows::Data::Pdf::PdfDocument;

pub enum Book {
    Large(crate::large::Index),
    Text(Vec<String>, std::collections::BTreeMap<usize, Vec<u8>>),
    Pdf(PdfDocument, usize),
}
impl Book {
    pub fn len(&self) -> usize {
        match self {
            Self::Large(index) => index.len(),
            Self::Text(v, _) => v.len(),
            Self::Pdf(_, n) => *n,
        }
    }
}

fn decode(data: &[u8]) -> String {
    if let Some((enc, n)) = encoding_rs::Encoding::for_bom(data) {
        return enc.decode(&data[n..]).0.into_owned();
    }
    match std::str::from_utf8(data) {
        Ok(s) => s.to_owned(),
        Err(_) => encoding_rs::GB18030.decode(data).0.into_owned(),
    }
}

fn plain(markup: &str) -> String {
    extract(markup, &mut vec![]).replace('\u{fffc}', "")
}
fn extract(markup: &str, links: &mut Vec<String>) -> String {
    let doc = Html::parse_document(markup);
    let mut out = String::new();
    for node in doc.root_element().descendants() {
        match node.value() {
            Node::Element(e) if matches!(e.name(), "img" | "image") => {
                if let Some(src) = e
                    .attr("src")
                    .or_else(|| e.attr("href"))
                    .or_else(|| e.attr("xlink:href"))
                {
                    links.push(src.into());
                    out.push('\u{fffc}');
                }
            }
            Node::Element(e) if matches!(e.name(), "h1" | "h2" | "h3") => out.push_str("\n§ "),
            Node::Element(e)
                if matches!(
                    e.name(),
                    "p" | "div"
                        | "br"
                        | "h1"
                        | "h2"
                        | "h3"
                        | "h4"
                        | "li"
                        | "tr"
                        | "section"
                        | "blockquote"
                ) =>
            {
                out.push('\n')
            }
            Node::Text(t)
                if !node.ancestors().any(|a| {
                    a.value().as_element().is_some_and(|e| {
                        matches!(e.name(), "head" | "script" | "style" | "noscript")
                    })
                }) =>
            {
                out.push_str(t)
            }
            _ => {}
        }
    }
    out.lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

// Stable sections keep the saved position independent of font size.
fn sections(s: &str, pages: &mut Vec<String>) {
    let mut buf = String::new();
    let mut count = 0;
    for c in s.chars() {
        buf.push(c);
        count += 1;
        if count >= 1200
            || (count >= 700 && matches!(c, '\n' | '。' | '！' | '？' | '.' | '!' | '?'))
        {
            if !buf.trim().is_empty() {
                pages.push(std::mem::take(&mut buf))
            } else {
                buf.clear()
            }
            count = 0;
        }
    }
    if !buf.trim().is_empty() {
        pages.push(buf)
    }
}

pub fn open(path: &Path) -> Result<Book> {
    let mut pages = vec![];
    let mut images = std::collections::BTreeMap::new();
    match path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "pdf" => {
            let doc = pdf::open(path)?;
            let n = doc.PageCount()? as usize;
            return Ok(Book::Pdf(doc, n));
        }
        "txt" if fs::metadata(path)?.len() > 8 * 1024 * 1024 => {
            if let Some(index) = crate::large::Index::build(path)? {
                return Ok(Book::Large(index));
            }
            ensure!(
                fs::metadata(path)?.len() <= 128 * 1024 * 1024,
                "非 UTF-8 文本超过 128 MiB"
            );
            chapters(&decode(&fs::read(path)?).replace("\r\n", "\n"), &mut pages)
        }
        "txt" => chapters(&decode(&fs::read(path)?).replace("\r\n", "\n"), &mut pages),
        "epub" => {
            let mut doc = epub::doc::EpubDoc::new(path)?;
            for i in 0..doc.get_num_chapters() {
                doc.set_current_chapter(i);
                if let Some((html, _)) = doc.get_current_str() {
                    let mut links = vec![];
                    let body = extract(&html, &mut links);
                    let mut base = doc.get_current_path().unwrap_or_default();
                    base.pop();
                    for (j, chunk) in body.split('\u{fffc}').enumerate() {
                        if j > 0
                            && let Some(link) = links.get(j - 1)
                        {
                            let mut name = base.clone();
                            for part in link.split('/') {
                                match part {
                                    ".." => {
                                        name.pop();
                                    }
                                    "." => {}
                                    _ => name.push(part.replace("%20", " ")),
                                }
                            }
                            if let Some(bytes) = doc.get_resource_by_path(name)
                                && image::guess_format(&bytes).is_ok()
                            {
                                images.insert(pages.len(), bytes);
                                pages.push("插图".into());
                            }
                        }
                        sections(chunk.trim(), &mut pages);
                    }
                }
            }
        }
        "mobi" | "azw3" => sections(&plain(&crate::mobi::read(&fs::read(path)?)?), &mut pages),
        _ => bail!("请选择 TXT、EPUB、MOBI、AZW3 或 PDF 文件"),
    }
    ensure!(!pages.is_empty(), "未找到可阅读的正文");
    Ok(Book::Text(pages, images))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chinese() {
        assert_eq!(decode(&[0xd6, 0xd0, 0xce, 0xc4]), "中文");
        assert_eq!(decode(b"\xff\xfeA\0"), "A");
    }
    #[test]
    fn markup() {
        assert_eq!(
            plain(
                "<head><title>skip</title></head><p>山<b>岚</b>&amp;风</p><script>skip</script><p>月</p>"
            ),
            "山岚&风\n\n月"
        )
    }
    #[test]
    fn unicode() {
        let s = "山🌿".repeat(1300);
        let mut v = vec![];
        sections(&s, &mut v);
        assert_eq!(v.len(), 3);
        assert_eq!(v.concat(), s)
    }
}

pub fn decode_image(bytes: &[u8], max: u32) -> Option<iced::widget::image::Handle> {
    let mut reader = image::io::Reader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::io::Limits::default();
    limits.max_image_width = Some(12000);
    limits.max_image_height = Some(12000);
    limits.max_alloc = Some(128 * 1024 * 1024);
    reader.limits(limits);
    let mut img = reader.decode().ok()?;
    if img.width() > max || img.height() > max {
        img = img.thumbnail(max, max)
    }
    Some(iced::widget::image::Handle::from_rgba(
        img.width(),
        img.height(),
        img.into_rgba8().into_raw(),
    ))
}

fn chapters(s: &str, pages: &mut Vec<String>) {
    let mut chunk = String::new();
    for line in s.lines() {
        let t = line.trim();
        if t.starts_with('第')
            && t.chars().take(12).any(|c| "章回卷节".contains(c))
            && t.chars().count() < 60
        {
            sections(&chunk, pages);
            chunk.clear();
            chunk.push_str("§ ");
        }
        chunk.push_str(line);
        chunk.push('\n');
    }
    sections(&chunk, pages)
}
pub fn chinese(s: &str) -> String {
    s.lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|line| {
            let mut buf = String::from("　　");
            for c in line.chars() {
                if "。！？：；，、）》」』”".contains(c) {
                    buf.push('\u{2060}')
                }
                buf.push(c)
            }
            buf
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}
#[test]
fn detects_chapter() {
    let mut v = vec![];
    chapters("序\n第一章 山\n风。", &mut v);
    assert_eq!(v.len(), 2);
    assert!(v[1].starts_with("§ 第一章"));
    assert!(chinese("风。").starts_with("　　风"));
}
