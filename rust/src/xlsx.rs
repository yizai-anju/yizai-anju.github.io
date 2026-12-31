//! 寫 .xlsx（不壓縮的 zip）
use crate::{build::Sheet, draw::Cell};
use std::fmt::Write;

fn crc(b: &[u8]) -> u32 { let mut t = [0u32; 256]; for (n, e) in t.iter_mut().enumerate() { let mut c = n as u32; for _ in 0..8 { c = if c & 1 == 1 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 } } *e = c } !b.iter().fold(!0u32, |c, &x| t[((c ^ x as u32) & 255) as usize] ^ (c >> 8)) }
fn esc(t: &str) -> String { let mut o = String::with_capacity(t.len()); for c in t.chars() { match c { '\0'..='\x08' | '\x0b' | '\x0c' | '\x0e'..='\x1f' => {} '&' => o += "&amp;", '<' => o += "&lt;", '>' => o += "&gt;", '"' => o += "&quot;", c => o.push(c) } } o }
fn col(i: usize) -> String { let c = (b'A' + (i % 26) as u8) as char; if i < 26 { c.to_string() } else { col(i / 26 - 1) + &c.to_string() } }
fn wid(t: &str) -> usize { t.chars().map(|c| if c > '\u{2e80}' { 2 } else { 1 }).sum() }
fn cell(o: &mut String, v: &Cell, r: usize, c: usize, st: &str) { match v { Cell::S(t) if t.is_empty() => {} Cell::N(n) if n.is_nan() => {} Cell::N(n) if n.is_finite() => { let _ = write!(o, "<c r=\"{}{r}\"{st}><v>{}</v></c>", col(c), v.text()); } _ => { let _ = write!(o, "<c r=\"{}{r}\" t=\"inlineStr\"{st}><is><t xml:space=\"preserve\">{}</t></is></c>", col(c), esc(&v.text())); } } }

pub fn write(sheets: &[Sheet]) -> Vec<u8> {
    const X: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#; const M: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"; const RN: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"; const P: &str = "http://schemas.openxmlformats.org/package/2006/";
    let mut files: Vec<(String, String)> = vec![];
    for (i, h) in sheets.iter().enumerate() {
        let mut o = format!(r#"{X}<worksheet xmlns="{M}"><sheetViews><sheetView workbookViewId="0"{}><pane ySplit="1" topLeftCell="A2" activePane="bottomLeft" state="frozen"/></sheetView></sheetViews><cols>"#, if i == 0 { r#" tabSelected="1""# } else { "" });
        for (c, t) in h.head.iter().enumerate() { let w = h.rows.iter().take(399).filter_map(|r| r.get(c)).map(|v| wid(&v.show())).max().unwrap_or(0).max(wid(t)).max(6) + 2; let _ = write!(o, r#"<col min="{0}" max="{0}" width="{1}" customWidth="1"/>"#, c + 1, w.min(70)); }
        o += r#"</cols><sheetData><row r="1">"#; for (c, t) in h.head.iter().enumerate() { cell(&mut o, &Cell::S(t.clone()), 1, c, " s=\"1\"") } o += "</row>";
        for (k, r) in h.rows.iter().enumerate() { let _ = write!(o, "<row r=\"{}\">", k + 2); for (c, v) in r.iter().enumerate() { cell(&mut o, v, k + 2, c, "") } o += "</row>" }
        let _ = write!(o, r#"</sheetData><autoFilter ref="A1:{}{}"/></worksheet>"#, col(h.head.len() - 1), h.rows.len() + 1); files.push((format!("xl/worksheets/sheet{}.xml", i + 1), o));
    }
    let each = |f: &dyn Fn(usize, &Sheet) -> String| sheets.iter().enumerate().map(|(i, s)| f(i + 1, s)).collect::<String>();
    files.push(("[Content_Types].xml".into(), format!(r#"{X}<Types xmlns="{P}content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/>{}</Types>"#, each(&|i, _| format!(r#"<Override PartName="/xl/worksheets/sheet{i}.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>"#)))));
    files.push(("_rels/.rels".into(), format!(r#"{X}<Relationships xmlns="{P}relationships"><Relationship Id="rId1" Type="{RN}/officeDocument" Target="xl/workbook.xml"/></Relationships>"#)));
    files.push(("xl/workbook.xml".into(), format!(r#"{X}<workbook xmlns="{M}" xmlns:r="{RN}"><sheets>{}</sheets></workbook>"#, each(&|i, s| format!(r#"<sheet name="{}" sheetId="{i}" r:id="rId{i}"/>"#, esc(&s.name))))));
    files.push(("xl/_rels/workbook.xml.rels".into(), format!(r#"{X}<Relationships xmlns="{P}relationships">{}<Relationship Id="rIdS" Type="{RN}/styles" Target="styles.xml"/></Relationships>"#, each(&|i, _| format!(r#"<Relationship Id="rId{i}" Type="{RN}/worksheet" Target="worksheets/sheet{i}.xml"/>"#)))));
    files.push(("xl/styles.xml".into(), format!(r#"{X}<styleSheet xmlns="{M}"><fonts count="2"><font><sz val="11"/><name val="Microsoft JhengHei"/></font><font><b/><sz val="11"/><color rgb="FFFFFFFF"/><name val="Microsoft JhengHei"/></font></fonts><fills count="3"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill><fill><patternFill patternType="solid"><fgColor rgb="FF00555E"/></patternFill></fill></fills><borders count="1"><border/></borders><cellStyleXfs count="1"><xf/></cellStyleXfs><cellXfs count="2"><xf xfId="0"/><xf xfId="0" fontId="1" fillId="2" applyFont="1" applyFill="1"/></cellXfs><cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles></styleSheet>"#)));
    let (mut out, mut cd) = (Vec::with_capacity(files.iter().map(|f| f.1.len() + 200).sum()), Vec::new());
    let put = |b: &mut Vec<u8>, l: &[(u32, usize)]| for (v, n) in l { b.extend(&v.to_le_bytes()[..*n]) };
    for (n, t) in &files {
        let (c, d, l, at) = (crc(t.as_bytes()), t.len() as u32, n.len() as u32, out.len() as u32);
        put(&mut out, &[(0x04034b50, 4), (20, 2), (0x800, 2), (0, 4), (33, 2), (c, 4), (d, 4), (d, 4), (l, 2), (0, 2)]); out.extend(n.as_bytes()); out.extend(t.as_bytes());
        put(&mut cd, &[(0x02014b50, 4), (20, 2), (20, 2), (0x800, 2), (0, 4), (33, 2), (c, 4), (d, 4), (d, 4), (l, 2), (0, 4), (0, 4), (0, 4), (at, 4)]); cd.extend(n.as_bytes());
    }
    let (n, at) = (files.len() as u32, out.len() as u32); out.extend(&cd); put(&mut out, &[(0x06054b50, 4), (0, 4), (n, 2), (n, 2), (cd.len() as u32, 4), (at, 4), (0, 2)]); out
}
