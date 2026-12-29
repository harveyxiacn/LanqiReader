use super::*;
use iced::widget::{column, rich_text, span, text_input};
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub page: usize,
    pub quote: String,
    pub memo: String,
}
#[derive(Default)]
pub struct Desk {
    pub show: bool,
    query: String,
    hits: Vec<(usize, String)>,
    quote: String,
    memo: String,
}
#[derive(Debug, Clone)]
pub enum Edit {
    Toggle,
    Query(String),
    Find,
    Found(Result<Vec<(usize, String)>, String>),
    Quote(String),
    Memo(String),
    Mark,
    Store,
    Erase(usize),
    Export,
    Done(Result<(), String>),
}
pub fn find(doc: &Loaded, q: &str) -> anyhow::Result<Vec<(usize, String)>> {
    let mut hits = vec![];
    let needle = q.trim().to_lowercase();
    anyhow::ensure!(!needle.is_empty(), "请输入关键词");
    let mut check = |n: usize, s: &str| {
        let lower = s.to_lowercase();
        if let Some(idx) = lower.find(&needle) {
            let start = lower[..idx].chars().count().saturating_sub(14);
            hits.push((n, s.chars().skip(start).take(60).collect()))
        }
    };
    match &*doc.book {
        Book::Large(index) => {
            for i in 0..index.len() {
                check(i, &index.page(i)?)
            }
        }
        Book::Text(v, _) => {
            for (i, s) in v.iter().enumerate() {
                check(i, s)
            }
        }
        Book::Pdf(_, n) => {
            let pdf = lopdf::Document::load(&doc.path)?;
            for i in 0..*n {
                if let Ok(s) = pdf.extract_text(&[i as u32 + 1]) {
                    check(i, &s)
                }
            }
        }
    }
    Ok(hits)
}
impl Reader {
    pub fn edit(&mut self, e: Edit) -> Task<Msg> {
        let Some(c) = &self.current else {
            return Task::none();
        };
        let d = &mut self.desk;
        use Edit::*;
        match e {
            Toggle => {
                d.show = !d.show;
                self.nav = None
            }
            Query(s) => d.query = s,
            Memo(s) => d.memo = s,
            Quote(s) => {
                d.quote = s;
                d.show = true;
                self.nav = None
            }
            Find => {
                let doc = c.clone();
                let query = d.query.clone();
                self.busy = true;
                return Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || find(&doc, &query))
                            .await
                            .map_err(|e| e.to_string())?
                            .map_err(|e| e.to_string())
                    },
                    |v| Msg::Edit(Found(v)),
                );
            }
            Found(r) => {
                self.busy = false;
                match r {
                    Ok(v) => {
                        if v.is_empty() {
                            self.error = "未找到匹配文字".into()
                        }
                        d.hits = v
                    }
                    Err(e) => self.error = e,
                }
            }
            Mark | Store => {
                let n = if matches!(e, Mark) {
                    Note {
                        page: c.page,
                        quote: String::new(),
                        memo: String::new(),
                    }
                } else {
                    Note {
                        page: c.page,
                        quote: std::mem::take(&mut d.quote),
                        memo: std::mem::take(&mut d.memo),
                    }
                };
                let notes = self.prefs.notes.entry(c.path.clone()).or_default();
                if !notes.contains(&n) {
                    notes.push(n);
                    notes.sort_by_key(|n| n.page);
                    self.save()
                }
            }
            Erase(i) => {
                if let Some(v) = self.prefs.notes.get_mut(&c.path)
                    && i < v.len()
                {
                    v.remove(i);
                    self.save()
                }
            }
            Export => {
                let mut md = format!("# {}\n", library::title(&c.path));
                for n in self.notes(c) {
                    md.push_str(&format!(
                        "\n## 第 {} 页\n\n> {}\n\n{}\n",
                        n.page + 1,
                        n.quote,
                        n.memo
                    ))
                }
                return Task::perform(
                    async move {
                        if let Some(file) = rfd::AsyncFileDialog::new()
                            .set_file_name("阅读笔记.md")
                            .save_file()
                            .await
                        {
                            file.write(md.as_bytes()).await.map_err(|e| e.to_string())?
                        }
                        Ok(())
                    },
                    |r| Msg::Edit(Done(r)),
                );
            }
            Done(Err(e)) => self.error = e,
            Done(Ok(())) => {}
        }
        Task::none()
    }
    fn notes(&self, c: &Loaded) -> &[Note] {
        self.prefs.notes.get(&c.path).map_or(&[], Vec::as_slice)
    }
    pub fn prose(&self, c: &Loaded, body: &str, z: f32) -> Element<'static, Msg> {
        let mut spans = Vec::new();
        for s in body.split_inclusive(['。', '！', '？', '\n', '.', '!', '?']) {
            let quote = s.trim().replace('\u{2060}', "");
            let marked = self
                .notes(c)
                .iter()
                .any(|n| n.page == c.page && !quote.is_empty() && n.quote == quote);
            let mut part = span(s.to_owned());
            if !quote.is_empty() {
                part = part.link(Msg::Edit(Edit::Quote(quote)))
            }
            if marked {
                part = part
                    .background(Color::from_rgb8(250, 218, 132))
                    .color(Color::BLACK)
            }
            spans.push(part)
        }
        rich_text(spans)
            .size(21. + z * 2.)
            .line_height(iced::widget::text::LineHeight::Relative(
                if self.prefs.layout == 2 { 2.2 } else { 1.8 },
            ))
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
            .into()
    }
    pub fn notebook<'a>(&'a self, c: &'a Loaded) -> Element<'a, Msg> {
        let d = &self.desk;
        let mut list = column![
            text("书内搜索").size(18),
            text_input("关键词，回车搜索", &d.query)
                .on_input(|s| Msg::Edit(Edit::Query(s)))
                .on_submit(Msg::Edit(Edit::Find)),
            row![
                action("搜索", Msg::Edit(Edit::Find)),
                action("加书签", Msg::Edit(Edit::Mark))
            ],
            text("摘录与笔记").size(18),
            text(if d.quote.is_empty() {
                "点击流式正文中的句子选取摘录"
            } else {
                &d.quote
            })
            .size(14),
            text_input("写下想法", &d.memo)
                .on_input(|s| Msg::Edit(Edit::Memo(s)))
                .on_submit(Msg::Edit(Edit::Store)),
            row![
                action("保存", Msg::Edit(Edit::Store)),
                action("导出 MD", Msg::Edit(Edit::Export))
            ]
        ]
        .spacing(12);
        for (i, n) in self.notes(c).iter().enumerate() {
            list = list.push(row![
                button(
                    text(format!(
                        "{} 页  {} {}",
                        n.page + 1,
                        if n.quote.is_empty() && n.memo.is_empty() {
                            "书签"
                        } else {
                            &n.quote
                        },
                        n.memo
                    ))
                    .size(14)
                )
                .width(Fill)
                .style(button::text)
                .on_press(Msg::Jump(n.page)),
                action("×", Msg::Edit(Edit::Erase(i)))
            ])
        }
        if !d.hits.is_empty() {
            list = list.push(text(format!("命中 {} 页", d.hits.len())))
        }
        for (i, s) in &d.hits {
            list = list.push(
                button(text(format!("{}   {s}", i + 1)).size(14))
                    .style(button::text)
                    .on_press(Msg::Jump(*i)),
            )
        }
        scrollable(list.padding(8)).width(264).height(Fill).into()
    }
}
#[test]
fn search_unicode() {
    let doc = Loaded::load("tests/fixtures/sample.epub".into(), None, 0).unwrap();
    assert_eq!(find(&doc, "山林").unwrap().len(), 2)
}

impl Desk {
    pub fn clear_quote(&mut self) {
        self.quote.clear();
    }
}
