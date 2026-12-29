use super::*;
use iced::widget::{column, text_input};
use std::{collections::BTreeMap, path::Path};

#[derive(Default, Serialize, Deserialize, Clone, Debug)]
pub struct Entry {
    #[serde(default)]
    pub changed: u64,
    pub page: usize,
    pub total: usize,
    pub favorite: bool,
}
pub type Shelf = BTreeMap<PathBuf, Entry>;
pub fn title(p: &Path) -> String {
    p.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
pub fn scan(root: PathBuf) -> Vec<PathBuf> {
    let mut dirs = vec![root];
    let mut files = vec![];
    while let Some(dir) = dirs.pop() {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        for e in entries.flatten() {
            let Ok(t) = e.file_type() else { continue };
            let p = e.path();
            if t.is_dir() {
                dirs.push(p)
            } else if t.is_file()
                && matches!(
                    p.extension()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_ascii_lowercase()
                        .as_str(),
                    "pdf" | "txt" | "epub" | "mobi" | "azw3"
                )
            {
                files.push(p)
            }
        }
    }
    files.sort();
    files
}

pub fn cover(p: &Path) -> Option<image::Handle> {
    match p.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "epub" => {
            let mut d = epub::doc::EpubDoc::new(p).ok()?;
            let (data, _) = d.get_cover()?;
            book::decode_image(&data, 260)
        }
        "pdf" => pdf::scaled(&pdf::open(p).ok()?, 0, 158.).ok(),
        _ => None,
    }
}

impl Reader {
    fn visible(&self) -> Vec<(&PathBuf, &Entry)> {
        let query = self.query.trim().to_lowercase();
        self.prefs
            .shelf
            .iter()
            .filter(|(p, e)| {
                (!self.favorites || e.favorite) && title(p).to_lowercase().contains(&query)
            })
            .collect()
    }
    pub fn covers(&mut self) -> Task<Msg> {
        let paths = self
            .visible()
            .into_iter()
            .skip(self.offset)
            .take(12)
            .map(|(p, _)| p.clone())
            .collect::<Vec<_>>();
        self.covers.retain(|p, _| paths.contains(p));
        let missing = paths
            .into_iter()
            .filter(|p| !self.covers.contains_key(p))
            .collect::<Vec<_>>();
        self.generation += 1;
        let id = self.generation;
        if missing.is_empty() {
            return Task::none();
        }
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || {
                    missing
                        .into_iter()
                        .map(|p| {
                            let h = cover(&p);
                            (p, h)
                        })
                        .collect::<Vec<_>>()
                })
                .await
                .unwrap_or_default()
            },
            move |v| Msg::Covers(id, v),
        )
    }
    pub fn library(&self) -> Element<'_, Msg> {
        let accent = self.theme().palette().primary;
        let entries = self.visible();
        let mut list = column![
            row![
                text("我的书房").size(32),
                horizontal_space(),
                action("扫描文件夹", Msg::Folder),
                button("添加书籍").padding([10, 18]).on_press(Msg::Pick)
            ]
            .align_y(Alignment::Center)
        ]
        .spacing(22)
        .padding(18)
        .max_width(1100);
        if let Some((p, n)) = self.prefs.recent.first() {
            list = list.push(
                row![
                    text("继续阅读").color(accent),
                    button(text(format!("{}    ·    第 {} 页", title(p), n + 1)))
                        .style(button::text)
                        .on_press(Msg::Open(p.clone())),
                    horizontal_space(),
                    action("清空最近", Msg::Clear)
                ]
                .align_y(Alignment::Center)
                .spacing(12),
            );
        }
        list = list.push(
            row![
                text_input("搜索书名", &self.query)
                    .on_input(Msg::Filter)
                    .padding(10)
                    .width(Fill),
                action(
                    if self.favorites {
                        "全部书籍"
                    } else {
                        "只看收藏"
                    },
                    Msg::Favorites
                ),
                action(if self.grid { "列表" } else { "封面" }, Msg::Grid),
                text(format!("{} 本", entries.len())).size(14)
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        );
        if entries.is_empty() {
            list = list.push(
                container(
                    column![
                        image(self.logo.clone().unwrap()).width(78),
                        text(if self.prefs.shelf.is_empty() {
                            "将一本书拖到这里"
                        } else {
                            "没有符合条件的书籍"
                        })
                        .size(25),
                        text("PDF    EPUB    MOBI    AZW3    TXT")
                            .size(14)
                            .color(accent)
                    ]
                    .spacing(18)
                    .align_x(Alignment::Center),
                )
                .center_x(Fill)
                .padding(48),
            )
        }
        let shown = entries
            .iter()
            .skip(self.offset)
            .take(12)
            .collect::<Vec<_>>();
        let cols = if self.grid { 3 } else { 1 };
        for group in shown.chunks(cols) {
            let mut line = row![].spacing(18);
            for (p, e) in group.iter().copied() {
                let ext = p
                    .extension()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_ascii_uppercase();
                let status = if e.total == 0 {
                    ext.clone()
                } else {
                    format!("{}  ·  {} / {}", ext, e.page + 1, e.total)
                };
                let mut item = column![].spacing(6);
                if self.grid {
                    let art: Element<Msg> = match self.covers.get(*p) {
                        Some(Some(h)) => image(h.clone()).height(140).into(),
                        _ => column![
                            image(self.logo.clone().unwrap()).width(46),
                            text(ext).size(16).color(accent)
                        ]
                        .spacing(14)
                        .align_x(Alignment::Center)
                        .into(),
                    };
                    item = item.push(container(art).center_x(Fill).center_y(152));
                }
                item = item
                    .push(text(title(p)).size(17))
                    .push(text(status).size(13).color(accent));
                let open = button(item)
                    .width(Fill)
                    .padding(12)
                    .on_press(Msg::Open((*p).clone()))
                    .style(button::secondary);
                let tools = row![
                    action(
                        if e.favorite { "已收藏" } else { "收藏" },
                        Msg::Star((*p).clone())
                    ),
                    horizontal_space(),
                    action("移出", Msg::Remove((*p).clone()))
                ]
                .align_y(Alignment::Center);
                if self.grid {
                    line = line.push(column![open, tools].width(Fill))
                } else {
                    line = line.push(
                        row![open, tools.width(180)]
                            .align_y(Alignment::Center)
                            .width(Fill),
                    )
                }
            }
            for _ in group.len()..cols {
                line = line.push(horizontal_space())
            }
            list = list.push(line)
        }
        if entries.len() > 12 {
            list = list.push(
                row![
                    button("上一组").on_press_maybe(
                        (self.offset > 0).then_some(Msg::ShelfPage(self.offset.saturating_sub(12)))
                    ),
                    text(format!(
                        "{} / {}",
                        self.offset / 12 + 1,
                        entries.len().div_ceil(12)
                    )),
                    button("下一组").on_press_maybe(
                        (self.offset + 12 < entries.len())
                            .then_some(Msg::ShelfPage(self.offset + 12))
                    )
                ]
                .spacing(14),
            )
        }
        scrollable(container(list).center_x(Fill))
            .id(scrollable::Id::new("shelf"))
            .height(Fill)
            .into()
    }
}
#[test]
fn folder_scan() {
    assert_eq!(scan("tests/fixtures".into()).len(), 5)
}
