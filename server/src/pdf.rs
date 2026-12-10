//! Payslip PDF with the built-in Helvetica font (no font files to ship).

use pdf_writer::{Content, Finish, Name, Pdf, Rect, Ref, Str};

pub struct Slip<'a> {
    pub business: &'a str,
    pub title: &'a str,
    pub period: &'a str,
    /// (label, value) pairs under the title: name, position, number...
    pub header: Vec<(&'a str, String)>,
    pub sections: Vec<(&'a str, Vec<(String, String)>)>,
    pub total: (&'a str, String),
    pub note: Option<String>,
    pub footer: &'a str,
}

/// WinAnsi covers Latin-1; anything else becomes `?`.
fn latin1(s: &str) -> Vec<u8> {
    s.chars()
        .map(|c| if (c as u32) < 256 { c as u8 } else { b'?' })
        .collect()
}

/// Rough Helvetica width, used to right-align amounts.
fn width(s: &str, size: f32) -> f32 {
    s.chars()
        .map(|c| match c {
            '0'..='9' | '.' | ',' | 'R' | 'p' => {
                if c == ',' || c == '.' {
                    0.28
                } else {
                    0.56
                }
            }
            ' ' => 0.28,
            _ => 0.55,
        })
        .sum::<f32>()
        * size
}

pub fn payslip(s: &Slip) -> Vec<u8> {
    let mut pdf = Pdf::new();
    let (catalog, tree, page, regular, bold, content) = (
        Ref::new(1),
        Ref::new(2),
        Ref::new(3),
        Ref::new(4),
        Ref::new(5),
        Ref::new(6),
    );
    pdf.catalog(catalog).pages(tree);
    pdf.pages(tree).kids([page]).count(1);
    let mut p = pdf.page(page);
    p.media_box(Rect::new(0.0, 0.0, 595.0, 842.0));
    p.parent(tree);
    p.contents(content);
    let mut res = p.resources();
    res.fonts()
        .pair(Name(b"F1"), regular)
        .pair(Name(b"F2"), bold);
    res.finish();
    p.finish();
    pdf.type1_font(regular)
        .base_font(Name(b"Helvetica"))
        .encoding_predefined(Name(b"WinAnsiEncoding"));
    pdf.type1_font(bold)
        .base_font(Name(b"Helvetica-Bold"))
        .encoding_predefined(Name(b"WinAnsiEncoding"));

    let mut c = Content::new();
    let (left, right) = (56.0, 539.0);
    let mut y = 780.0;
    let text = |c: &mut Content, font: &[u8], size: f32, x: f32, y: f32, t: &str| {
        c.begin_text();
        c.set_font(Name(font), size);
        c.next_line(x, y);
        c.show(Str(&latin1(t)));
        c.end_text();
    };
    let rule = |c: &mut Content, y: f32, gray: f32| {
        c.set_stroke_gray(gray);
        c.set_line_width(0.6);
        c.move_to(left, y);
        c.line_to(right, y);
        c.stroke();
    };

    text(&mut c, b"F2", 16.0, left, y, s.business);
    y -= 24.0;
    text(
        &mut c,
        b"F1",
        12.0,
        left,
        y,
        &format!("{} - {}", s.title, s.period),
    );
    y -= 14.0;
    rule(&mut c, y, 0.2);
    y -= 22.0;
    for (label, value) in &s.header {
        text(&mut c, b"F1", 10.0, left, y, label);
        text(&mut c, b"F2", 10.0, left + 120.0, y, value);
        y -= 16.0;
    }
    for (title, lines) in &s.sections {
        y -= 12.0;
        text(&mut c, b"F2", 11.0, left, y, title);
        y -= 6.0;
        rule(&mut c, y, 0.75);
        y -= 16.0;
        for (label, amount) in lines {
            text(&mut c, b"F1", 10.0, left, y, label);
            text(&mut c, b"F1", 10.0, right - width(amount, 10.0), y, amount);
            y -= 16.0;
        }
    }
    y -= 8.0;
    rule(&mut c, y + 10.0, 0.2);
    text(&mut c, b"F2", 12.0, left, y - 6.0, s.total.0);
    text(
        &mut c,
        b"F2",
        12.0,
        right - width(&s.total.1, 12.0),
        y - 6.0,
        &s.total.1,
    );
    y -= 40.0;
    if let Some(note) = &s.note {
        for line in note.lines().take(8) {
            text(&mut c, b"F1", 9.0, left, y, line);
            y -= 13.0;
        }
    }
    text(&mut c, b"F1", 8.0, left, 40.0, s.footer);
    pdf.stream(content, &c.finish());
    pdf.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makes_a_pdf() {
        let bytes = payslip(&Slip {
            business: "Kopi Senja",
            title: "Slip gaji",
            period: "Desember 2026",
            header: vec![("Nama", "Sari Dewi".into())],
            sections: vec![("Tunjangan", vec![("Transport".into(), "Rp300.000".into())])],
            total: ("Diterima", "Rp4.350.000".into()),
            note: Some("Catatan".into()),
            footer: "HAILY",
        });
        assert!(bytes.starts_with(b"%PDF-"));
        assert!(bytes.windows(9).any(|w| w == b"Sari Dewi"));
    }
}
