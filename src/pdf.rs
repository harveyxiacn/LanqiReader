use anyhow::{Result, ensure};
use iced::widget::image::Handle;
use std::path::Path;
use windows::{
    Data::Pdf::{PdfDocument, PdfPageRenderOptions},
    Graphics::Imaging::*,
    Storage::{StorageFile, Streams::InMemoryRandomAccessStream},
    core::HSTRING,
};

pub fn open(path: &Path) -> Result<PdfDocument> {
    let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(path.as_os_str()))?.join()?;
    let doc = PdfDocument::LoadFromFileAsync(&file)?.join()?;
    ensure!(doc.PageCount()? > 0, "PDF 没有页面");
    Ok(doc)
}

pub fn render(doc: &PdfDocument, n: usize) -> Result<Handle> {
    scaled(doc, n, 1800.)
}
pub fn scaled(doc: &PdfDocument, n: usize, width: f32) -> Result<Handle> {
    let page = doc.GetPage(n as u32)?;
    let size = page.Size()?;
    ensure!(size.Width > 0. && size.Height > 0., "页面尺寸无效");
    let scale = (width / size.Width).min((width * 1.7) / size.Height);
    let opts = PdfPageRenderOptions::new()?;
    opts.SetDestinationWidth((size.Width * scale).max(1.) as u32)?;
    opts.SetDestinationHeight((size.Height * scale).max(1.) as u32)?;
    let stream = InMemoryRandomAccessStream::new()?;
    page.RenderWithOptionsToStreamAsync(&stream, &opts)?
        .join()?;
    page.Close()?;
    stream.Seek(0)?;
    let bitmap = BitmapDecoder::CreateAsync(&stream)?.join()?;
    let rgba = bitmap
        .GetPixelDataTransformedAsync(
            BitmapPixelFormat::Rgba8,
            BitmapAlphaMode::Straight,
            &BitmapTransform::new()?,
            ExifOrientationMode::IgnoreExifOrientation,
            ColorManagementMode::DoNotColorManage,
        )?
        .join()?
        .DetachPixelData()?;
    Ok(Handle::from_rgba(
        bitmap.PixelWidth()?,
        bitmap.PixelHeight()?,
        rgba.to_vec(),
    ))
}
