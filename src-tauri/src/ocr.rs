type Words = Vec<(i32, i32, String)>;

#[cfg(not(windows))]
pub fn read(_: &str) -> Result<Words, String> {
    Err("OCR lokal tersedia di Windows.".into())
}

#[cfg(windows)]
pub fn read(image: &str) -> Result<Words, String> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    if image.len() > 4_000_000 {
        return Err("Gambar terlalu besar.".into());
    }
    let bytes = STANDARD.decode(image).map_err(|_| "Gambar tidak valid.")?;
    recognize(&bytes).map_err(|_| "OCR Windows tidak tersedia.".into())
}

#[cfg(windows)]
fn recognize(bytes: &[u8]) -> windows::core::Result<Words> {
    use windows::{
        Graphics::Imaging::BitmapDecoder,
        Media::Ocr::OcrEngine,
        Storage::Streams::{DataWriter, InMemoryRandomAccessStream},
    };
    let stream = InMemoryRandomAccessStream::new()?;
    let writer = DataWriter::CreateDataWriter(&stream)?;
    writer.WriteBytes(bytes)?;
    writer.StoreAsync()?.join()?;
    writer.DetachStream()?;
    stream.Seek(0)?;
    let decoder = BitmapDecoder::CreateAsync(&stream)?.join()?;
    let max = OcrEngine::MaxImageDimension()?.min(3600);
    if decoder.PixelWidth()? > max || decoder.PixelHeight()? > max {
        return Ok(vec![]);
    }
    let bitmap = decoder.GetSoftwareBitmapAsync()?.join()?;
    let result = OcrEngine::TryCreateFromUserProfileLanguages()?
        .RecognizeAsync(&bitmap)?
        .join()?;
    let mut words = vec![];
    for line in result.Lines()? {
        for word in line.Words()? {
            let r = word.BoundingRect()?;
            words.push((
                r.X as i32,
                (r.Y + r.Height / 2.) as i32,
                word.Text()?.to_string(),
            ));
        }
    }
    Ok(words)
}
