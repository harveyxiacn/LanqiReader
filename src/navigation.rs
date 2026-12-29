use super::*;
#[derive(Debug, Clone, Default)]
pub struct Panel {
    start: usize,
    pub toc: Vec<(String, usize)>,
    thumbs: Vec<(usize, image::Handle)>,
}
pub fn build(c: &Loaded, start: usize) -> Panel {
    let mut panel = Panel {
        start,
        ..Panel::default()
    };
    match &*c.book {
        Book::Pdf(doc, n) => {
            if let Ok(pdf) = lopdf::Document::load(&c.path)
                && let Ok(toc) = pdf.get_toc()
            {
                panel.toc = toc
                    .toc
                    .into_iter()
                    .filter(|t| t.page > 0 && t.page <= *n)
                    .map(|t| (t.title, t.page - 1))
                    .collect();
            }
            for i in start..(start + 6).min(*n) {
                if let Ok(handle) = pdf::scaled(doc, i, 180.) {
                    panel.thumbs.push((i, handle))
                }
            }
        }
        Book::Large(index) => {
            for i in start..(start + 6).min(index.len()) {
                if let Ok(s) = index.page(i) {
                    panel.toc.push((s.trim().chars().take(28).collect(), i))
                }
            }
        }
        Book::Text(v, _) => {
            for (i, s) in v.iter().enumerate().skip(start).take(6) {
                panel.toc.push((s.trim().chars().take(28).collect(), i));
            }
        }
    }
    panel
}
pub fn view<'a>(p: &'a Panel, c: &Loaded) -> Element<'a, Msg> {
    let mut list = column![row![
        button("上一组")
            .style(button::text)
            .on_press_maybe((p.start >= 6).then(|| Msg::Navigate(p.start - 6))),
        button("下一组")
            .style(button::text)
            .on_press_maybe((p.start + 6 < c.book.len()).then_some(Msg::Navigate(p.start + 6)))
    ]]
    .spacing(12);
    for (s, i) in &p.toc {
        list = list.push(
            button(text(format!("{}   {s}", i + 1)).size(14))
                .on_press(Msg::Jump(*i))
                .style(button::text)
                .width(Fill),
        );
    }
    for (i, h) in &p.thumbs {
        list = list.push(
            button(
                column![
                    image(h.clone()).width(136),
                    text(format!("第 {} 页", i + 1)).size(13)
                ]
                .spacing(4),
            )
            .on_press(Msg::Jump(*i))
            .style(if *i == c.page {
                button::primary
            } else {
                button::secondary
            }),
        );
    }
    scrollable(list).width(210).height(Fill).into()
}
use iced::widget::column;
