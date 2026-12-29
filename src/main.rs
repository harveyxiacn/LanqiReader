#![windows_subsystem = "windows"]
mod book;
mod large;
mod library;
mod mobi;
mod navigation;
mod notes;
mod pdf;
mod storage;
mod transfer;
use book::Book;
use iced::{
    Alignment, Color, Element, Fill, Font, Size, Task, Theme, keyboard,
    widget::{button, column, container, horizontal_space, image, row, scrollable, slider, text},
    window,
};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf, sync::Arc};

fn main() -> iced::Result {
    iced::application("岚栖阅读   ·   Lanqi Reader", Reader::update, Reader::view)
        .window(window::Settings {
            icon: window::icon::from_rgba(
                ::image::load_from_memory(include_bytes!("../assets/mark.png"))
                    .unwrap()
                    .to_rgba8()
                    .into_raw(),
                128,
                128,
            )
            .ok(),
            size: Size::new(1120., 800.),
            min_size: Some(Size::new(820., 540.)),
            ..Default::default()
        })
        .centered()
        .default_font(Font::with_name("Microsoft YaHei"))
        .theme(Reader::theme)
        .subscription(|_| {
            iced::event::listen_with(|event, status, _| match event {
                iced::Event::Window(window::Event::FileDropped(p)) => Some(Msg::Open(p)),
                iced::Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                    if matches!(status, iced::event::Status::Captured) && !modifiers.control() {
                        return None;
                    }
                    match key {
                        keyboard::Key::Named(keyboard::key::Named::F11) => Some(Msg::Focus),
                        keyboard::Key::Named(keyboard::key::Named::Tab) if modifiers.control() => {
                            Some(Msg::Next)
                        }
                        keyboard::Key::Character(c)
                            if modifiers.control() && c.eq_ignore_ascii_case("w") =>
                        {
                            Some(Msg::CloseActive)
                        }
                        keyboard::Key::Character(c)
                            if modifiers.control() && c.eq_ignore_ascii_case("f") =>
                        {
                            Some(Msg::Edit(notes::Edit::Toggle))
                        }
                        keyboard::Key::Character(c)
                            if modifiers.control() && c.eq_ignore_ascii_case("d") =>
                        {
                            Some(Msg::Edit(notes::Edit::Mark))
                        }
                        keyboard::Key::Named(
                            keyboard::key::Named::ArrowLeft | keyboard::key::Named::PageUp,
                        ) => Some(Msg::Step(-1)),
                        keyboard::Key::Named(
                            keyboard::key::Named::ArrowRight | keyboard::key::Named::PageDown,
                        ) => Some(Msg::Step(1)),
                        keyboard::Key::Named(keyboard::key::Named::Escape) => Some(Msg::Escape),
                        keyboard::Key::Character(c)
                            if modifiers.control() && c.eq_ignore_ascii_case("o") =>
                        {
                            Some(Msg::Pick)
                        }
                        _ => None,
                    }
                }
                _ => None,
            })
        })
        .run_with(|| {
            let mut prefs = storage::load(&config()).unwrap_or_default();
            if let Some(root) = portable() {
                prefs.relocate(&root)
            }
            let mut app = Reader {
                grid: true,
                logo: book::decode_image(include_bytes!("../assets/mark.png"), 128),
                prefs,
                ..Default::default()
            };
            let task = std::env::args_os()
                .nth(1)
                .map(|p| app.update(Msg::Open(p.into())))
                .unwrap_or_else(|| app.covers());
            (app, task)
        })
}
fn portable() -> Option<PathBuf> {
    let root = std::env::current_exe().ok()?.parent()?.to_owned();
    root.join("portable.flag").is_file().then_some(root)
}
fn config() -> PathBuf {
    if let Some(root) = portable() {
        return root.join("Data/reading.json");
    }

    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_else(|| ".".into()))
        .join("LanqiReader")
        .join("reading.json")
}
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[serde(default)]
struct Prefs {
    base: Option<PathBuf>,
    notes: std::collections::BTreeMap<PathBuf, Vec<notes::Note>>,
    shelf: library::Shelf,
    recent: Vec<(PathBuf, usize)>,
    night: bool,
    zoom: i16,
    #[serde(default)]
    layout: u8,
}
#[derive(Default)]
struct Reader {
    fit: bool,
    tabs: Vec<PathBuf>,
    focus: bool,
    desk: notes::Desk,
    grid: bool,
    favorites: bool,
    offset: usize,
    query: String,
    generation: u64,
    covers: std::collections::HashMap<PathBuf, Option<image::Handle>>,
    logo: Option<image::Handle>,
    prefs: Prefs,
    current: Option<Loaded>,
    busy: bool,
    error: String,
    nav: Option<navigation::Panel>,
}
#[derive(Clone)]
struct Loaded {
    chunk: String,
    path: PathBuf,
    book: Arc<Book>,
    page: usize,
    picture: Option<image::Handle>,
}
impl Loaded {
    fn load(path: PathBuf, known: Option<Arc<Book>>, page: usize) -> anyhow::Result<Self> {
        let book = match known {
            Some(b) => b,
            None => Arc::new(book::open(&path)?),
        };
        let page = page.min(book.len() - 1);
        let mut chunk = String::new();
        let picture = match &*book {
            Book::Large(index) => {
                chunk = index.page(page)?;
                None
            }
            Book::Pdf(doc, _) => Some(pdf::render(doc, page)?),
            Book::Text(_, images) => images
                .get(&page)
                .and_then(|bytes| book::decode_image(bytes, 2048)),
        };
        Ok(Self {
            chunk,
            path,
            book,
            page,
            picture,
        })
    }
}
impl std::fmt::Debug for Loaded {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Loaded").field(&self.page).finish()
    }
}
#[derive(Debug, Clone)]
enum Msg {
    Fit,
    Transfer(transfer::Operation),
    Transferred(Result<Option<Box<Prefs>>, String>),
    Focus,
    Escape,
    Close(PathBuf),
    Next,
    CloseActive,
    Edit(notes::Edit),
    Folder,
    Scanned(Vec<PathBuf>),
    Filter(String),
    Favorites,
    Grid,
    Star(PathBuf),
    Remove(PathBuf),
    ShelfPage(usize),
    Covers(u64, Vec<(PathBuf, Option<image::Handle>)>),
    Navigate(usize),
    Panel(navigation::Panel),
    ClosePanel,
    Pick,
    Open(PathBuf),
    Ready(Result<Loaded, String>),
    Home,
    Step(isize),
    Jump(usize),
    Night,
    Layout,
    Zoom(i16),
    Clear,
    Cancel,
}
fn action(label: &str, msg: Msg) -> Element<'_, Msg> {
    button(text(label).size(15))
        .padding([8, 14])
        .style(button::text)
        .on_press(msg)
        .into()
}
fn paper() -> scrollable::Id {
    scrollable::Id::new("paper")
}
impl Reader {
    fn theme(&self) -> Theme {
        let (bg, ink, accent) = if self.prefs.night {
            (0x192522, 0xdce6df, 0x83cfb4)
        } else {
            (0xf7f6ef, 0x223831, 0x236c58)
        };
        Theme::custom(
            "竹影".into(),
            iced::theme::Palette {
                background: Color::from_rgb8((bg >> 16) as u8, (bg >> 8) as u8, bg as u8),
                text: Color::from_rgb8((ink >> 16) as u8, (ink >> 8) as u8, ink as u8),
                primary: Color::from_rgb8((accent >> 16) as u8, (accent >> 8) as u8, accent as u8),
                ..Theme::Light.palette()
            },
        )
    }
    fn save(&mut self) {
        let path = config();
        let result = storage::store(&path, &self.prefs);
        if result.is_err() {
            self.error = "无法保存阅读进度，请检查本地目录权限".into()
        }
    }
    fn request(&mut self, path: PathBuf, book: Option<Arc<Book>>, page: usize) -> Task<Msg> {
        self.busy = true;
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || Loaded::load(path, book, page))
                    .await
                    .map_err(|_| "解析失败，请检查文件是否完整".to_string())?
                    .map_err(|e| format!("无法打开 · {e}"))
            },
            Msg::Ready,
        )
    }
    fn update(&mut self, msg: Msg) -> Task<Msg> {
        if self.busy
            && !matches!(
                msg,
                Msg::Covers(..)
                    | Msg::Transferred(_)
                    | Msg::Edit(notes::Edit::Found(_))
                    | Msg::Ready(_)
                    | Msg::Panel(_)
                    | Msg::Cancel
            )
        {
            return Task::none();
        }
        if !matches!(msg, Msg::Covers(..)) {
            self.error.clear();
        }
        match msg {
            Msg::Fit => self.fit = !self.fit,
            Msg::Transfer(op) => {
                self.busy = true;
                return transfer::start(op, self.prefs.clone());
            }
            Msg::Transferred(r) => {
                self.busy = false;
                match r {
                    Ok(Some(data)) => {
                        self.prefs = *data;
                        self.save();
                        self.covers.clear();
                        if self.error.is_empty() {
                            self.error = "数据操作完成".into()
                        }
                        return self.covers();
                    }
                    Ok(None) => {}
                    Err(e) => self.error = e,
                }
            }

            Msg::Focus => {
                if self.current.is_some() {
                    self.focus = !self.focus;
                    self.nav = None;
                    self.desk.show = false;
                }
            }
            Msg::Escape => {
                if self.focus {
                    self.focus = false
                } else if self.desk.show || self.nav.is_some() {
                    self.desk.show = false;
                    self.nav = None
                } else {
                    return self.update(Msg::Home);
                }
            }
            Msg::CloseActive => {
                if let Some(c) = &self.current {
                    return self.update(Msg::Close(c.path.clone()));
                }
            }
            Msg::Next => {
                if !self.tabs.is_empty() {
                    let next = self
                        .current
                        .as_ref()
                        .and_then(|c| self.tabs.iter().position(|p| p == &c.path))
                        .map_or(0, |i| (i + 1) % self.tabs.len());
                    return self.update(Msg::Open(self.tabs[next].clone()));
                }
            }
            Msg::Close(p) => {
                self.tabs.retain(|path| path != &p);
                if self.current.as_ref().is_some_and(|c| c.path == p) {
                    self.current = None;
                    self.focus = false;
                    return self.update(Msg::Next);
                }
            }

            Msg::Edit(e) => {
                self.focus = false;
                return self.edit(e);
            }
            Msg::Folder => {
                return Task::perform(
                    async {
                        let Some(dir) = rfd::AsyncFileDialog::new().pick_folder().await else {
                            return Msg::Cancel;
                        };
                        tokio::task::spawn_blocking(move || {
                            Msg::Scanned(library::scan(dir.path().into()))
                        })
                        .await
                        .unwrap_or(Msg::Cancel)
                    },
                    |msg| msg,
                );
            }
            Msg::Scanned(paths) => {
                self.current = None;
                self.focus = false;
                for p in paths {
                    self.prefs.shelf.entry(p).or_default();
                }
                self.save();
                self.query.clear();
                self.favorites = false;
                return self.update(Msg::ShelfPage(0));
            }
            Msg::Filter(s) => {
                self.query = s;
                return self.update(Msg::ShelfPage(0));
            }
            Msg::Favorites => {
                self.favorites = !self.favorites;
                return self.update(Msg::ShelfPage(0));
            }
            Msg::Grid => self.grid = !self.grid,
            Msg::ShelfPage(n) => {
                self.offset = n;
                return Task::batch([
                    self.covers(),
                    scrollable::snap_to(
                        scrollable::Id::new("shelf"),
                        scrollable::RelativeOffset::START,
                    ),
                ]);
            }
            Msg::Covers(id, v) => {
                if self.generation == id {
                    self.covers.extend(v)
                }
            }
            Msg::Star(p) => {
                if let Some(e) = self.prefs.shelf.get_mut(&p) {
                    e.favorite = !e.favorite;
                    e.changed = transfer::now();
                }
                self.save();
                if self.favorites {
                    return self.update(Msg::ShelfPage(0));
                }
            }
            Msg::Remove(p) => {
                self.prefs.shelf.remove(&p);
                self.prefs.recent.retain(|(path, _)| path != &p);
                self.save();
                return self.update(Msg::ShelfPage(0));
            }

            Msg::Navigate(start) => {
                self.desk.show = false;
                if let Some(c) = &self.current {
                    let doc = c.clone();
                    self.busy = true;
                    return Task::perform(
                        async move {
                            tokio::task::spawn_blocking(move || navigation::build(&doc, start))
                                .await
                                .unwrap_or_default()
                        },
                        Msg::Panel,
                    );
                }
            }
            Msg::Panel(panel) => {
                self.busy = false;
                self.nav = Some(panel)
            }
            Msg::ClosePanel => self.nav = None,
            Msg::Pick => {
                return Task::perform(
                    async {
                        rfd::AsyncFileDialog::new()
                            .add_filter("电子书", &["pdf", "epub", "txt", "mobi", "azw3"])
                            .pick_file()
                            .await
                    },
                    |r| r.map_or(Msg::Cancel, |f| Msg::Open(f.path().into())),
                );
            }
            Msg::Open(p) => {
                self.desk = Default::default();
                self.nav = None;
                let p = std::path::absolute(&p).unwrap_or(p);
                if p.is_dir() {
                    return Task::perform(
                        async move {
                            tokio::task::spawn_blocking(move || library::scan(p))
                                .await
                                .unwrap_or_default()
                        },
                        Msg::Scanned,
                    );
                }
                let n = self
                    .prefs
                    .recent
                    .iter()
                    .find(|(x, _)| *x == p)
                    .map_or_else(|| self.prefs.shelf.get(&p).map_or(0, |e| e.page), |v| v.1);
                return self.request(p, None, n);
            }
            Msg::Ready(r) => {
                self.busy = false;
                match r {
                    Ok(doc) => {
                        self.prefs.recent.retain(|(p, _)| p != &doc.path);
                        self.prefs.recent.insert(0, (doc.path.clone(), doc.page));
                        self.prefs.recent.truncate(8);
                        let entry = self.prefs.shelf.entry(doc.path.clone()).or_default();
                        entry.page = doc.page;
                        entry.total = doc.book.len();
                        entry.changed = transfer::now();
                        self.desk.clear_quote();
                        if !self.tabs.contains(&doc.path) {
                            self.tabs.push(doc.path.clone());
                        }
                        self.current = Some(doc);
                        self.save();
                        return scrollable::snap_to(paper(), scrollable::RelativeOffset::START);
                    }
                    Err(e) => self.error = e,
                }
            }
            Msg::Step(d) => {
                if let Some(c) = &self.current {
                    return self.update(Msg::Jump(c.page.saturating_add_signed(d)));
                }
            }
            Msg::Jump(n) => {
                if let Some(c) = &self.current
                    && n < c.book.len()
                    && n != c.page
                {
                    return self.request(c.path.clone(), Some(c.book.clone()), n);
                }
            }
            Msg::Night => {
                self.prefs.night = !self.prefs.night;
                self.save()
            }
            Msg::Layout => {
                self.prefs.layout = (self.prefs.layout % 3 + 1) % 3;
                self.save()
            }
            Msg::Zoom(d) => {
                self.fit = false;
                self.prefs.zoom = (self.prefs.zoom.saturating_add(d)).clamp(-4, 10);
                self.save()
            }
            Msg::Home => {
                self.focus = false;
                self.current = None;
                return self.covers();
            }
            Msg::Clear => {
                self.prefs.recent.clear();
                self.save()
            }
            Msg::Cancel => {}
        }
        Task::none()
    }
    fn view(&self) -> Element<'_, Msg> {
        let mut bar =
            row![action("岚栖阅读", Msg::Home), horizontal_space()].align_y(Alignment::Center);
        if let Some(c) = &self.current {
            bar = bar
                .push(action("沉浸", Msg::Focus))
                .push(action("笔记", Msg::Edit(notes::Edit::Toggle)))
                .push(action(
                    "目录",
                    if self.nav.is_some() {
                        Msg::ClosePanel
                    } else {
                        Msg::Navigate(c.page / 6 * 6)
                    },
                ))
                .push(if c.picture.is_some() {
                    action(if self.fit { "实际宽度" } else { "整页" }, Msg::Fit)
                } else {
                    action(
                        ["原文", "中文", "疏朗"][self.prefs.layout as usize % 3],
                        Msg::Layout,
                    )
                })
                .push(action("A−", Msg::Zoom(-1)))
                .push(action("A＋", Msg::Zoom(1)))
        }
        bar = bar
            .push(action(
                if self.prefs.night { "日间" } else { "夜间" },
                Msg::Night,
            ))
            .push(action("打开文件", Msg::Pick));
        if self.current.is_none() {
            use transfer::Operation::*;
            bar = bar
                .push(action("导入数据", Msg::Transfer(Import)))
                .push(action("导出数据", Msg::Transfer(Export)))
                .push(action("同步文件夹", Msg::Transfer(Sync)))
        }
        let mut root = column![].spacing(10).padding(16);
        if !self.focus {
            root = root.push(bar);
            if !self.tabs.is_empty() {
                let mut strip = row![].spacing(8);
                for p in &self.tabs {
                    let active = self.current.as_ref().is_some_and(|c| &c.path == p);
                    let name = p
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .chars()
                        .take(24)
                        .collect::<String>();
                    strip = strip.push(
                        row![
                            button(text(name).size(14))
                                .style(if active {
                                    button::primary
                                } else {
                                    button::text
                                })
                                .on_press(Msg::Open(p.clone())),
                            button("×")
                                .style(button::text)
                                .on_press(Msg::Close(p.clone()))
                        ]
                        .align_y(Alignment::Center),
                    );
                }
                root = root.push(
                    scrollable(strip)
                        .direction(scrollable::Direction::Horizontal(Default::default()))
                        .height(46),
                );
            }
        }
        if self.busy {
            root = root.push(text("正在载入…").size(14))
        }
        if !self.error.is_empty() {
            root = root.push(
                text(&self.error)
                    .size(14)
                    .color(self.theme().palette().danger),
            )
        }
        let accent = self.theme().palette().primary;
        if let Some(c) = &self.current {
            let z = self.prefs.zoom.clamp(-4, 10) as f32;
            let body: Element<'_, Msg> = match &*c.book {
                Book::Large(_) => container(self.prose(c, &c.chunk, z))
                    .width(Fill)
                    .max_width(720)
                    .padding(14)
                    .into(),
                Book::Text(..) if c.picture.is_some() => {
                    image(c.picture.clone().unwrap()).width(Fill).into()
                }
                Book::Text(v, _) => {
                    let (heading, body) = v[c.page]
                        .strip_prefix("§ ")
                        .map(|s| s.split_once('\n').unwrap_or((s, "")))
                        .unwrap_or(("", &v[c.page]));
                    let mut page = column![].spacing(24);
                    if !heading.is_empty() {
                        page = page.push(text(heading).size(31. + z).color(accent));
                    }
                    container(page.push(self.prose(
                        c,
                        &if self.prefs.layout == 0 {
                            body.to_owned()
                        } else {
                            book::chinese(body)
                        },
                        z,
                    )))
                    .width(Fill)
                    .max_width(720)
                    .padding(14)
                    .into()
                }
                Book::Pdf(..) => image(c.picture.clone().unwrap()).width(Fill).into(),
            };
            let content = container(body).width(Fill).center_x(Fill);
            let scroller = if c.picture.is_some() {
                scrollable(container(content).width(810. + z * 85.)).direction(
                    scrollable::Direction::Both {
                        horizontal: Default::default(),
                        vertical: Default::default(),
                    },
                )
            } else {
                scrollable(content)
            };
            let mut reading = row![].spacing(16).height(Fill);
            if let Some(nav) = &self.nav {
                reading = reading.push(navigation::view(nav, c));
            }
            if self.desk.show {
                reading = reading.push(self.notebook(c));
            }
            let n = c.book.len();
            let paper_view: Element<Msg> = if self.fit
                && let Some(h) = &c.picture
            {
                image(h.clone())
                    .width(Fill)
                    .height(Fill)
                    .content_fit(iced::ContentFit::Contain)
                    .into()
            } else {
                container(scroller.id(paper()).height(Fill))
                    .center_x(Fill)
                    .height(Fill)
                    .into()
            };
            root = root.push(reading.push(paper_view));
            if self.focus {
                return root.into();
            }
            root = root.push(
                row![
                    button("上一页")
                        .style(button::text)
                        .on_press_maybe((c.page > 0).then_some(Msg::Step(-1))),
                    slider(0.0..=(n - 1).max(1) as f64, c.page as f64, |v| Msg::Jump(
                        v as usize
                    )),
                    text(format!("{} / {}", c.page + 1, n)).size(14),
                    button("下一页")
                        .style(button::text)
                        .on_press_maybe((c.page + 1 < n).then_some(Msg::Step(1)))
                ]
                .spacing(16)
                .align_y(Alignment::Center),
            );
        } else {
            root = root.push(self.library());
        }
        root.into()
    }
}

#[cfg(test)]
mod formats {
    use super::*;
    fn sample(ext: &str) -> Loaded {
        Loaded::load(
            std::path::absolute(format!("tests/fixtures/sample.{ext}")).unwrap(),
            None,
            0,
        )
        .unwrap()
    }
    #[test]
    fn txt() {
        let doc = sample("txt");
        assert!(doc.book.len() > 1);
        assert_eq!(
            Loaded::load(doc.path, Some(doc.book.clone()), 999)
                .unwrap()
                .page,
            doc.book.len() - 1
        )
    }
    #[test]
    fn epub() {
        let doc = sample("epub");
        let Book::Text(v, _) = &*doc.book else {
            panic!()
        };
        assert_eq!(v, &["山林 b", "山林 a", "插图", "§ 山峰"]);
        assert!(
            Loaded::load(doc.path, Some(doc.book), 2)
                .unwrap()
                .picture
                .is_some()
        )
    }
    #[test]
    fn azw3() {
        let doc = sample("azw3");
        let Book::Text(v, _) = &*doc.book else {
            panic!()
        };
        assert_eq!(v, &["Lanqi 晨雾"])
    }
    #[test]
    fn mobi() {
        let doc = sample("mobi");
        let Book::Text(v, _) = &*doc.book else {
            panic!()
        };
        assert_eq!(v, &["Lanqi 晨雾"])
    }
    #[test]
    fn pdf() {
        let doc = sample("pdf");
        assert_eq!(navigation::build(&doc, 0).toc, vec![("Lanqi".into(), 0)]);
        assert_eq!(notes::find(&doc, "reader").unwrap().len(), 1);
        assert_eq!(doc.book.len(), 1);
        assert!(
            pdf::scaled(
                match &*doc.book {
                    Book::Pdf(d, _) => d,
                    _ => panic!(),
                },
                0,
                180.
            )
            .is_ok()
        );
        let image::Handle::Rgba { pixels, .. } = doc.picture.unwrap() else {
            panic!()
        };
        assert!(
            pixels
                .as_chunks::<4>()
                .0
                .iter()
                .any(|p| p[1] > p[0] && p[1] > p[2])
        )
    }
}

#[test]
fn focus_escape_and_tabs() {
    let mut r = Reader::default();
    let path: PathBuf = "tests/fixtures/sample.txt".into();
    r.current = Some(Loaded::load(path.clone(), None, 0).unwrap());
    r.tabs.push(path);
    let _ = r.update(Msg::Focus);
    assert!(r.focus);
    let _ = r.update(Msg::Escape);
    assert!(!r.focus && r.current.is_some());
    let _ = r.update(Msg::CloseActive);
    assert!(r.current.is_none() && r.tabs.is_empty());
}
