//! Taking a page out of the app: as a picture, a PDF to print, or a calendar
//! file.

use jiff::civil::Date;
use std::io::{BufReader, Error, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// What the copy of the app that draws a picture is to show.
pub const VIEW: &str = "NITYA_PANCHANG_VIEW";

/// Rows and columns of colors, three bytes each.
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub rgb: Vec<u8>,
}

impl Picture {
    pub fn open(file: &Path) -> Result<Picture, Error> {
        let mut png = png::Decoder::new(BufReader::new(std::fs::File::open(file)?));
        png.set_transformations(png::Transformations::normalize_to_color8());
        let mut png = png.read_info()?;
        let mut data = vec![0; png.output_buffer_size().ok_or_else(|| Error::other("the picture is too large"))?];
        let info = png.next_frame(&mut data)?;
        let samples = info.color_type.samples();
        if samples < 3 {
            return Err(Error::other("the picture has no colors"));
        }
        let rgb = data[..info.buffer_size()].chunks_exact(samples).flat_map(|p| [p[0], p[1], p[2]]).collect();
        Ok(Picture { width: info.width as usize, height: info.height as usize, rgb })
    }

    fn row(&self, y: usize) -> &[u8] {
        &self.rgb[y * self.width * 3..(y + 1) * self.width * 3]
    }

    /// How often the color changes from side to side: 0 between two panels,
    /// a few times between the rows of one, many times across words.
    fn changes(&self, y: usize) -> usize {
        let row = self.row(y);
        row.chunks_exact(3).zip(row.chunks_exact(3).skip(1)).filter(|(a, b)| a != b).count()
    }

    /// Without the empty rows at the end, but for `margin` of them.
    pub fn trim(&mut self, margin: usize) {
        let used = (0..self.height).rev().find(|y| self.changes(*y) > 0).map_or(0, |y| y + 1);
        self.height = self.height.min(used + margin);
        self.rgb.truncate(self.height * self.width * 3);
    }

    pub fn save(&self, file: &Path) -> Result<(), Error> {
        let to = std::io::BufWriter::new(std::fs::File::create(file)?);
        let mut png = png::Encoder::new(to, self.width as u32, self.height as u32);
        png.set_color(png::ColorType::Rgb);
        png.write_header()?.write_image_data(&self.rgb)?;
        Ok(())
    }

    /// Where to part it into pieces of at most `most` rows: at the calmest
    /// place in the last third of each.
    fn pieces(&self, most: usize) -> Vec<(usize, usize)> {
        let (mut pieces, mut top) = (Vec::new(), 0);
        while self.height - top > most {
            let limit = top + most;
            let cut = (top + most * 2 / 3..=limit).rev().min_by_key(|y| self.changes(*y)).unwrap_or(limit);
            pieces.push((top, cut));
            top = cut;
        }
        pieces.push((top, self.height));
        pieces
    }

    /// A PDF of A4 pages, as many as it takes; on its side if it is wide.
    pub fn pdf(&self) -> Vec<u8> {
        const MARGIN: f64 = 24.0;
        let on_side = self.width as f64 > self.height as f64 * 1.1;
        let (wide, tall) = if on_side { (841.89, 595.28) } else { (595.28, 841.89) };
        let (room, height) = (wide - 2.0 * MARGIN, tall - 2.0 * MARGIN);
        // A little too tall for a page is better made smaller than parted.
        let scale = room / self.width as f64;
        let fit = height / self.height as f64;
        let scale = if fit < scale && fit > scale * 0.8 { fit } else { scale };
        let pieces = self.pieces(((height / scale).ceil() as usize).max(2));

        let mut pdf = Pdf::default();
        let kids: Vec<String> = (0..pieces.len()).map(|i| format!("{} 0 R", 3 + i * 3)).collect();
        pdf.object(b"<< /Type /Catalog /Pages 2 0 R >>");
        pdf.object(format!("<< /Type /Pages /Count {} /Kids [{}] >>", pieces.len(), kids.join(" ")).as_bytes());
        for (i, (from, to)) in pieces.into_iter().enumerate() {
            let (page, rows) = (3 + i * 3, to - from);
            let (w, h) = (self.width as f64 * scale, rows as f64 * scale);
            let place = format!("q {w:.2} 0 0 {h:.2} {:.2} {:.2} cm /P Do Q", (wide - w) / 2.0, tall - MARGIN - h);
            pdf.object(
                format!(
                    "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {wide} {tall}] /Contents {} 0 R \
                     /Resources << /XObject << /P {} 0 R >> >> >>",
                    page + 1,
                    page + 2
                )
                .as_bytes(),
            );
            pdf.stream("", place.as_bytes());
            let data = &self.rgb[from * self.width * 3..to * self.width * 3];
            let kind = format!(
                "/Type /XObject /Subtype /Image /Width {} /Height {rows} /ColorSpace /DeviceRGB \
                 /BitsPerComponent 8 /Filter /FlateDecode",
                self.width
            );
            pdf.stream(&kind, &miniz_oxide::deflate::compress_to_vec_zlib(data, 6));
        }
        pdf.finish()
    }
}

/// Numbered objects one after the other, and where each begins.
#[derive(Default)]
struct Pdf {
    bytes: Vec<u8>,
    starts: Vec<usize>,
}

impl Pdf {
    fn object(&mut self, body: &[u8]) {
        if self.bytes.is_empty() {
            self.bytes.extend(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
        }
        self.starts.push(self.bytes.len());
        self.bytes.extend(format!("{} 0 obj\n", self.starts.len()).as_bytes());
        self.bytes.extend(body);
        self.bytes.extend(b"\nendobj\n");
    }

    fn stream(&mut self, kind: &str, data: &[u8]) {
        let mut body = format!("<< {kind} /Length {} >>\nstream\n", data.len()).into_bytes();
        body.extend(data);
        body.extend(b"\nendstream");
        self.object(&body);
    }

    fn finish(mut self) -> Vec<u8> {
        let (table, count) = (self.bytes.len(), self.starts.len() + 1);
        self.bytes.extend(format!("xref\n0 {count}\n0000000000 65535 f \n").as_bytes());
        for start in &self.starts {
            self.bytes.extend(format!("{start:010} 00000 n \n").as_bytes());
        }
        let end = format!("trailer\n<< /Size {count} /Root 1 0 R >>\nstartxref\n{table}\n%%EOF\n");
        self.bytes.extend(end.as_bytes());
        self.bytes
    }
}

/// Draws the page `view` with a second copy of the app, `program`, that opens
/// no window, and saves it as a PDF or a PNG.
pub fn save_page(program: &Path, view: &str, pdf: bool, file: &Path) -> Result<(), Error> {
    let drawn = std::env::temp_dir().join(format!("nitya-panchang-{}.png", std::process::id()));
    // Now and then a graphics driver fails at so large a picture, or hangs, so
    // it is tried again, at last in a smaller size and with more time.
    // None takes pictures higher than 8192, so the long year is less fine.
    let fine = if view.starts_with("year") { "1.5" } else { "2" };
    let tries = [(fine, 10), (fine, 10), ("1", 30)];
    let done = tries.into_iter().any(|(scale, seconds)| {
        let _ = std::fs::remove_file(&drawn);
        draw(program, view, scale, Duration::from_secs(seconds), &drawn).unwrap_or(false)
    });
    let picture = Picture::open(&drawn);
    let _ = std::fs::remove_file(&drawn);
    if !done {
        return Err(Error::other("the page could not be drawn"));
    }
    let mut picture = picture?;
    picture.trim(32);
    if pdf { std::fs::write(file, picture.pdf()) } else { picture.save(file) }
}

/// Whether it was drawn in time.
fn draw(program: &Path, view: &str, scale: &str, limit: Duration, to: &Path) -> Result<bool, Error> {
    // Taller than any page; what stays empty is cut off. A year takes three
    // columns, and the tables of degrees need the width.
    let size = match view.split(' ').next() {
        Some("year") => "1060x5400",
        Some("degrees") => "1060x3900",
        _ => "860x3900",
    };
    let mut child = Command::new(program)
        .env("RUVI_SNAPSHOT", to)
        .env("RUVI_SNAPSHOT_SCALE", scale)
        .env("RUVI_WINDOW_SIZE", size)
        .env(VIEW, view)
        .stdin(Stdio::null())
        .spawn()?;
    let end = Instant::now() + limit;
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status.success() && to.exists());
        }
        if Instant::now() > end {
            child.kill()?;
            child.wait()?;
            return Ok(false);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// An iCalendar file with these days, for Google Calendar, Outlook and
/// phones. `now` is Unix seconds.
pub fn calendar(name: &str, days: &[(Date, String)], now: f64) -> Vec<u8> {
    let stamp = jiff::Timestamp::from_second(now as i64).unwrap_or_default().strftime("%Y%m%dT%H%M%SZ").to_string();
    let mut out = Vec::new();
    let mut line = |text: String| {
        // At most 75 bytes a line; the next begins with a space.
        let mut room = 75;
        for c in text.chars() {
            if c.len_utf8() > room {
                out.extend(b"\r\n ");
                room = 74;
            }
            room -= c.len_utf8();
            let _ = write!(out, "{c}");
        }
        out.extend(b"\r\n");
    };
    let clean = |s: &str| s.replace('\\', "\\\\").replace(';', "\\;").replace(',', "\\,").replace('\n', "\\n");
    line("BEGIN:VCALENDAR".into());
    line("VERSION:2.0".into());
    line("PRODID:-//Nitya Panchang//EN".into());
    line("CALSCALE:GREGORIAN".into());
    line(format!("X-WR-CALNAME:{}", clean(name)));
    for (i, (date, what)) in days.iter().enumerate() {
        let next = date.saturating_add(jiff::Span::new().days(1));
        // The same day and place in the list again is the same event.
        let nth = days[..i].iter().rev().take_while(|(d, _)| d == date).count();
        line("BEGIN:VEVENT".into());
        line(format!("UID:{}-{nth}-{:x}@nitya-panchang", date.strftime("%Y%m%d"), mark(name)));
        line(format!("DTSTAMP:{stamp}"));
        line(format!("DTSTART;VALUE=DATE:{}", date.strftime("%Y%m%d")));
        line(format!("DTEND;VALUE=DATE:{}", next.strftime("%Y%m%d")));
        line(format!("SUMMARY:{}", clean(what)));
        line("TRANSP:TRANSPARENT".into());
        line("END:VEVENT".into());
    }
    line("END:VCALENDAR".into());
    out
}

/// A number that stays the same for the same text (FNV-1a).
fn mark(text: &str) -> u32 {
    text.bytes().fold(0x811c_9dc5, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193))
}
