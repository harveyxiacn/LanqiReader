use crate::pdf;
use anyhow::{Result, bail, ensure};
use scraper::{Html, Node};
use std::{fs, path::Path};
use windows::Data::Pdf::PdfDocument;

#[derive(Clone)]
pub enum Book {
    Text(Vec<String>),
    Pdf(PdfDocument, usize),
}
impl Book {
    pub fn len(&self) -> usize {
        match self {
            Self::Text(v) => v.len(),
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
    let doc = Html::parse_document(markup);
    let mut out = String::new();
    for node in doc.root_element().descendants() {
        match node.value() {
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
        "txt" => sections(&decode(&fs::read(path)?).replace("\r\n", "\n"), &mut pages),
        "epub" => {
            let mut doc = epub::doc::EpubDoc::new(path)?;
            for i in 0..doc.get_num_chapters() {
                doc.set_current_chapter(i);
                if let Some((html, _)) = doc.get_current_str() {
                    sections(&plain(&html), &mut pages)
                }
            }
        }
        "mobi" => sections(&plain(&crate::mobi::read(&fs::read(path)?)?), &mut pages),
        _ => bail!("请选择 TXT、EPUB、MOBI 或 PDF 文件"),
    }
    ensure!(!pages.is_empty(), "未找到可阅读的正文");
    Ok(Book::Text(pages))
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
