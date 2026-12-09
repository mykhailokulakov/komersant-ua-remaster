
use encoding_rs::IBM866;
use std::{collections::BTreeMap, collections::BTreeSet, fmt, fs, io::Write, path::Path};

pub const DS_BASE: usize = 0x16290;
const CODE_SEGS: [usize; 5] = [0x0000, 0x05d0, 0x0ab6, 0x0db6, 0x13f2];
const DATA_FROM: [(usize, usize); 1] = [(0x0ab6, 0x205b)];
const MOV_DI: u8 = 0xbf;
const PUSH_CS_DI: [u8; 2] = [0x0e, 0x57];
pub const SET_ROUTINE_OFFSETS: [u16; 6] = [0x0530, 0x055a, 0x0569, 0x05be, 0x05de, 0x05ff];
const SYSTEM_SEGMENT: [u8; 2] = [0x62, 0x14];

fn is_set_call(bytes: Option<&[u8]>) -> bool {
    bytes.is_some_and(|b| {
        b[0] == 0x9a
            && b[3..5] == SYSTEM_SEGMENT
            && SET_ROUTINE_OFFSETS.contains(&u16::from_le_bytes([b[1], b[2]]))
    })
}

fn operand_is_set(image: &[u8], site: usize) -> bool {
    is_set_call(image.get(site + 5..site + 10))
        || (image.get(site + 5) == Some(&0xb8)
            && image.get(site + 8) == Some(&0x50)
            && is_set_call(image.get(site + 9..site + 14)))
}
const CREDIT_LABEL_IDS: [&str; 1] = ["ds_0354"];
const KYIV_IDS: [&str; 1] = ["ds_038d"];
pub const HEADER: &str = "id\taddr\tuk\tcontext\tspeaker";
pub const PART_NAMES: [&str; 3] = ["part1.tsv", "part2.tsv", "part3.tsv"];
pub const RU_PART: &str = "ru.tsv";
pub const RU_HEADER: &str = "id\tru";
pub const FILE_NAMES: [&str; 4] = ["part1.tsv", "part2.tsv", "part3.tsv", RU_PART];

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub id: String,
    pub addr: String,
    pub ru: String,
    pub uk: String,
    pub context: String,
    pub speaker: String,
}

#[derive(Debug, PartialEq)]
pub enum CatalogueError {
    Io {
        path: String,
        message: String,
    },
    Spec {
        line: usize,
        message: String,
    },
    Tsv {
        file: String,
        line: usize,
        message: String,
    },
    Merge(Vec<String>),
}

impl fmt::Display for CatalogueError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Io { path, message } => write!(f, "{path}: {message}"),
            Self::Spec { line, message } => {
                write!(f, "spec/ds-typed-constants.md line {line}: {message}")
            }
            Self::Tsv {
                file,
                line,
                message,
            } => write!(f, "{file} line {line}: {message}"),
            Self::Merge(problems) => write!(f, "{}\nnothing written", problems.join("\n")),
        }
    }
}

impl CatalogueError {
    fn with_file(self, name: &str) -> Self {
        match self {
            Self::Tsv { line, message, .. } => Self::Tsv {
                file: name.into(),
                line,
                message,
            },
            other => other,
        }
    }
}

type Result<T> = std::result::Result<T, CatalogueError>;

fn io_error(path: &str, e: &std::io::Error, hint: &str) -> CatalogueError {
    CatalogueError::Io {
        path: path.into(),
        message: format!("{e}{hint}"),
    }
}

fn entry(id: String, addr: String, ru: String, context: String) -> Entry {
    Entry {
        id,
        addr,
        ru,
        uk: String::new(),
        context,
        speaker: String::new(),
    }
}

pub fn cp866(b: &[u8]) -> String {
    IBM866.decode_without_bom_handling(b).0.into_owned()
}

fn read(root: &Path, rel: &str) -> Result<String> {
    fs::read_to_string(root.join(rel)).map_err(|e| io_error(rel, &e, " (an input is missing)"))
}

fn tsv_error(file: &str, line: usize, message: String) -> CatalogueError {
    CatalogueError::Tsv {
        file: file.into(),
        line,
        message,
    }
}

fn tsv_rows<'a>(text: &'a str) -> Vec<(usize, Vec<&'a str>)> {
    (1..)
        .zip(text.lines())
        .filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|(n, l)| (n, l.split('\t').collect()))
        .collect()
}

fn tsv_hex(file: &str, line: usize, row: &[&str], i: usize) -> Result<usize> {
    row.get(i)
        .and_then(|s| usize::from_str_radix(s.trim(), 16).ok())
        .ok_or_else(|| {
            tsv_error(
                file,
                line,
                format!("field {} is not a hex number in {row:?}", i + 1),
            )
        })
}

pub fn inline_literals(
    image: &[u8],
    seg: usize,
    start: usize,
    end: usize,
    procs: &[usize],
) -> Vec<(usize, Vec<usize>)> {
    let cend = DATA_FROM
        .iter()
        .find(|d| d.0 == seg)
        .map_or(end, |d| seg * 16 + d.1 - 1);
    let (mut found, set_operand_sites) = reference_sites(image, seg, start, cend);
    let len = |a: usize| image[a] as usize + 1;
    found.retain(|&a, _| !procs.iter().any(|&b| a < b && b < a + len(a)));
    let stops: BTreeSet<usize> = found.keys().chain(procs.iter()).copied().collect();
    let mut out = Vec::new();
    let mut pc = start;
    while pc <= cend {
        if let Some(sites) = found.get(&pc) {
            if !sites.iter().any(|s| set_operand_sites.contains(s)) {
                out.push((pc, sites.clone()));
            }
            pc += len(pc);
        } else if image[pc] == 0 && pc + 1 < image.len() && image[pc + 1] == 0 {
            while pc <= cend && image[pc] == 0 {
                pc += 1;
            }
        } else {
            pc = stops
                .range(pc + 1..)
                .next()
                .copied()
                .unwrap_or(cend + 1)
                .min(cend + 1);
        }
    }
    out
}

fn reference_sites(
    image: &[u8],
    seg: usize,
    start: usize,
    cend: usize,
) -> (BTreeMap<usize, Vec<usize>>, BTreeSet<usize>) {
    let mut found: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let mut set_operand_sites = BTreeSet::new();
    let mut i = start;
    while i + 5 <= cend + 1 {
        if image[i] == MOV_DI && image[i + 3..i + 5] == PUSH_CS_DI {
            let addr = seg * 16 + u16::from_le_bytes([image[i + 1], image[i + 2]]) as usize;
            if (start..=cend).contains(&addr) {
                found.entry(addr).or_default().push(i);
                if operand_is_set(image, i) {
                    set_operand_sites.insert(i);
                }
            }
            i += 5;
        } else {
            i += 1;
        }
    }
    (found, set_operand_sites)
}

#[derive(Debug, PartialEq)]
pub enum DsLayout {
    PascalStrings { size: usize },
    EncodedRows { width: usize },
}

#[derive(Debug, PartialEq)]
pub struct DsTable {
    pub offset: usize,
    pub layout: DsLayout,
    pub stride: usize,
    pub count: usize,
    pub context: String,
    pub verbatim: bool,
    pub line: usize,
}

fn is_procedure_token(t: &str) -> bool {
    let (unit, proc_part) = t.split_once('.').map_or((t, None), |(u, p)| (u, Some(p)));
    let unit_ok = unit == "MAIN"
        || (unit.len() == 5
            && unit.starts_with('U')
            && unit[1..].chars().all(|c| c.is_ascii_hexdigit()));
    let proc_ok = proc_part.is_none_or(|p| {
        p.strip_prefix("proc_")
            .is_some_and(|h| h.len() == 4 && h.chars().all(|c| c.is_ascii_hexdigit()))
    });
    unit_ok && proc_ok
}

pub fn ds_tables(spec: &str) -> Result<Vec<DsTable>> {
    let mut tables = Vec::new();
    let (mut offset, mut layout, mut stride, mut count): (
        Option<usize>,
        Option<DsLayout>,
        usize,
        usize,
    ) = (None, None, 0, 0);
    for (n, line) in spec.lines().enumerate() {
        let bad = |message: String| CatalogueError::Spec {
            line: n + 1,
            message,
        };
        let num = |s: &str| -> Result<usize> {
            let d = s.split(|c: char| !c.is_ascii_digit()).next().unwrap_or("");
            d.parse::<usize>()
                .map_err(|_| bad(format!("no number in {s:?}")))
        };
        let after = |s: &str, key: &str| -> Result<usize> {
            num(s
                .split(key)
                .nth(1)
                .ok_or_else(|| bad(format!("missing {key:?}")))?)
        };
        if line.starts_with("## ") {
            offset = None;
            layout = None;
        } else if let Some(r) = line.strip_prefix("- **DS offset:** `DS:") {
            offset = Some(
                r.get(..4)
                    .and_then(|h| usize::from_str_radix(h, 16).ok())
                    .ok_or_else(|| bad(format!("bad DS offset in {line:?}")))?,
            );
        } else if let Some(r) = line.strip_prefix("- **Element:** string[") {
            layout = Some(DsLayout::PascalStrings { size: num(r)? });
            stride = after(r, "stride ")?;
            count = after(r, "**count:** ")?;
        } else if let Some(r) = line
            .strip_prefix("- **Element:** ")
            .filter(|r| r.contains(" bytes per row"))
        {
            let width = num(r)?;
            (layout, stride, count) = (
                Some(DsLayout::EncodedRows { width }),
                width,
                after(r, "**count:** ")?,
            );
        } else if let (Some(r), Some(o), true) = (
            line.strip_prefix("- **Used by:** "),
            offset,
            layout.is_some(),
        ) {
            let mut procs: Vec<&str> = Vec::new();
            for t in r
                .split_whitespace()
                .map(|t| t.trim_end_matches([',', ';', '.']))
            {
                if is_procedure_token(t) && !procs.contains(&t) {
                    procs.push(t);
                }
            }
            let layout = layout.take().expect("checked by the match guard");
            tables.push(DsTable {
                offset: o,
                layout,
                stride,
                count,
                context: procs.join(", "),
                verbatim: r.contains("kept verbatim"),
                line: n + 1,
            });
            offset = None;
        }
    }
    Ok(tables)
}

struct Proc {
    seg: usize,
    start: usize,
    name: String,
}

fn read_procs(root: &Path) -> Result<Vec<Proc>> {
    let text = read(root, "re/procs.tsv")?;
    let file = "re/procs.tsv";
    tsv_rows(&text)
        .iter()
        .filter(|(_, r)| r[0] == "proc")
        .map(|(n, r)| {
            let name = r.get(4).ok_or_else(|| {
                tsv_error(
                    file,
                    *n,
                    format!("proc row has {} fields, want 5 or more", r.len()),
                )
            })?;
            Ok(Proc {
                seg: tsv_hex(file, *n, r, 1)?,
                start: tsv_hex(file, *n, r, 3)?,
                name: name.to_string(),
            })
        })
        .collect()
}

fn reference_context(procs: &[Proc], seg: usize, sites: &[usize]) -> String {
    let mut ctx: Vec<&str> = Vec::new();
    for &s in sites {
        if let Some(p) = procs.iter().rfind(|p| p.seg == seg && p.start <= s) {
            if !ctx.contains(&p.name.as_str()) {
                ctx.push(&p.name);
            }
        }
    }
    ctx.join(", ")
}

fn inline_entries(root: &Path, image: &[u8], procs: &[Proc]) -> Result<Vec<Entry>> {
    let (file, mut out) = ("re/segments.tsv", Vec::new());
    for (n, r) in tsv_rows(&read(root, file)?) {
        let seg = tsv_hex(file, n, &r, 0)?;
        if !CODE_SEGS.contains(&seg) {
            continue;
        }
        let (start, end) = (tsv_hex(file, n, &r, 1)?, tsv_hex(file, n, &r, 2)?);
        if end >= image.len() || start > end {
            return Err(tsv_error(
                file,
                n,
                format!("segment {seg:04x} range {start:x}..{end:x} is not inside re/image.bin"),
            ));
        }
        let starts: Vec<usize> = procs
            .iter()
            .filter(|p| p.seg == seg)
            .map(|p| p.start)
            .collect();
        for (addr, sites) in inline_literals(image, seg, start, end, &starts) {
            let off = addr - seg * 16;
            let text = image
                .get(addr + 1..addr + 1 + image[addr] as usize)
                .ok_or_else(|| {
                    tsv_error(
                        file,
                        n,
                        format!("literal at {seg:04x}:{off:04x} runs past re/image.bin"),
                    )
                })?;
            out.push(entry(
                format!("str_{seg:04x}_{off:04x}"),
                format!("{seg:04X}:{off:04X}"),
                cp866(text),
                reference_context(procs, seg, &sites),
            ));
        }
    }
    Ok(out)
}

fn ds_text(image: &[u8], t: &DsTable, o: usize) -> Option<String> {
    let at = DS_BASE + o;
    match t.layout {
        DsLayout::PascalStrings { size } => {
            let n = *image.get(at)? as usize;
            (n <= size)
                .then(|| image.get(at + 1..at + 1 + n))
                .flatten()
                .map(cp866)
        }
        DsLayout::EncodedRows { width } => {
            let row = image.get(at..at + width)?;
            Some(cp866(
                &row.iter()
                    .zip(1u8..)
                    .map(|(b, col)| b.wrapping_add(col))
                    .collect::<Vec<u8>>(),
            ))
        }
    }
}

fn ds_entries(root: &Path, image: &[u8]) -> Result<Vec<Entry>> {
    let mut out = Vec::new();
    for t in ds_tables(&read(root, "spec/ds-typed-constants.md")?)? {
        for k in 0..t.count {
            let o = t.offset + k * t.stride;
            let text = ds_text(image, &t, o).ok_or_else(|| CatalogueError::Spec {
                line: t.line,
                message: format!("DS:{o:04X} is outside the image or longer than its string type"),
            })?;
            if text.is_empty() {
                continue;
            }
            let id = format!("ds_{o:04x}");
            let mut e = entry(id.clone(), format!("DS:{o:04X}"), text, t.context.clone());
            if t.verbatim {
                let label = CREDIT_LABEL_IDS.contains(&id.as_str());
                e.context.push_str(if label {
                    " (credit screen label, translated)"
                } else {
                    " (credit, verbatim)"
                });
                if KYIV_IDS.contains(&id.as_str()) {
                    e.uk = e.ru.replacen('Е', "Ї", 1);
                } else if !label {
                    e.uk = e.ru.clone();
                }
            }
            out.push(e);
        }
    }
    Ok(out)
}

const SCREEN_IMAGE: (usize, usize, usize) = (0x0ab6, 0x205b, 4000);

fn image_entries(image: &[u8]) -> Result<Vec<Entry>> {
    let (seg, off, _) = SCREEN_IMAGE;
    let bytes = screen_image(image)?;
    let mut out = Vec::new();
    for (row, cells) in bytes.chunks(160).enumerate() {
        let text = cp866(&cells.iter().step_by(2).copied().collect::<Vec<u8>>());
        if !has_letter_run(&text, 3) {
            continue;
        }
        let o = off + row * 160;
        let mut e = entry(
            format!("img_{seg:04x}_{o:04x}"),
            format!("{seg:04X}:{o:04X}"),
            text,
            format!("U0AB6 (screen image row {row}, banner, verbatim)"),
        );
        e.uk = e.ru.clone();
        out.push(e);
    }
    Ok(out)
}

pub const SCREEN_IMAGE_FILE: &str = "img_0ab6_205b.bin";

fn screen_image(image: &[u8]) -> Result<&[u8]> {
    let (seg, off, len) = SCREEN_IMAGE;
    let at = seg * 16 + off;
    image.get(at..at + len).ok_or_else(|| CatalogueError::Io {
        path: "re/image.bin".into(),
        message: format!("screen image {seg:04X}:{off:04X} runs past the image"),
    })
}

fn read_image(root: &Path) -> Result<Vec<u8>> {
    fs::read(root.join("re/image.bin")).map_err(|e| io_error("re/image.bin", &e, " (an input is missing)"))
}

pub fn write_screen_image(root: &Path, dir: &Path) -> Result<()> {
    let image = read_image(root)?;
    write_via_temp(dir, &[(SCREEN_IMAGE_FILE, screen_image(&image)?)])
}

pub fn screen_image_problems(root: &Path, dir: &Path) -> Vec<String> {
    let fresh = read_image(root).and_then(|image| screen_image(&image).map(<[u8]>::to_vec));
    match (fresh, fs::read(dir.join(SCREEN_IMAGE_FILE))) {
        (Ok(fresh), Ok(committed)) if fresh == committed => vec![],
        (Err(e), _) => vec![e.to_string()],
        _ => vec![format!("{SCREEN_IMAGE_FILE} differs from 0AB6:205B; run catalogue generate")],
    }
}

fn has_letter_run(text: &str, n: usize) -> bool {
    let mut run = 0;
    for c in text.chars() {
        run = if c.is_alphabetic() { run + 1 } else { 0 };
        if run >= n {
            return true;
        }
    }
    false
}

const RUNTIME_ERROR: &[u8] = b"Runtime error \0 at \0";

fn rtl_entries(root: &Path, image: &[u8]) -> Result<Vec<Entry>> {
    let file = "re/segments.tsv";
    let text = read(root, file)?;
    let rows = tsv_rows(&text);
    let Some(row) = rows.iter().find(|(_, r)| r.get(3) == Some(&"SYSTEM")) else {
        return Ok(Vec::new());
    };
    let (n, r) = (row.0, &row.1);
    let (seg, start, end) = (
        tsv_hex(file, n, r, 0)?,
        tsv_hex(file, n, r, 1)?,
        tsv_hex(file, n, r, 2)?,
    );
    let window = image
        .get(start..=end)
        .ok_or_else(|| tsv_error(file, n, "SYSTEM segment is not inside re/image.bin".into()))?;
    let at = window
        .windows(RUNTIME_ERROR.len())
        .position(|w| w == RUNTIME_ERROR)
        .ok_or_else(|| CatalogueError::Io {
            path: "re/image.bin".into(),
            message: "the System runtime-error text was not found".into(),
        })?;
    let off = start + at - seg * 16;
    let texts = [("Runtime error ", 0), (" at ", 15)];
    Ok(texts
        .iter()
        .map(|(t, d)| {
            entry(
                format!("rtl_{seg:04x}_{:04x}", off + d),
                format!("{seg:04X}:{:04X}", off + d),
                (*t).into(),
                "SYSTEM.Halt (runtime-error line, NUL-terminated)".into(),
            )
        })
        .collect())
}

pub fn extract(root: &Path) -> Result<Vec<Entry>> {
    let image = read_image(root)?;
    let procs = read_procs(root)?;
    let mut out = inline_entries(root, &image, &procs)?;
    out.extend(ds_entries(root, &image)?);
    out.extend(image_entries(&image)?);
    out.extend(rtl_entries(root, &image)?);
    Ok(out)
}

fn esc(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '\t' => o.push_str("\\t"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                o.push_str(&format!("\\x{:02x}", c as u32))
            }
            c => o.push(c),
        }
    }
    o
}

fn unesc(s: &str) -> std::result::Result<String, String> {
    let c: Vec<char> = s.chars().collect();
    let (mut o, mut i) = (String::new(), 0);
    while i < c.len() {
        if c[i] != '\\' {
            o.push(c[i]);
            i += 1;
            continue;
        }
        let (decoded, used) = match c.get(i + 1) {
            Some('x') => match c.get(i + 2..i + 4) {
                Some(h) if h.iter().all(char::is_ascii_hexdigit) => {
                    let b = u8::from_str_radix(&h.iter().collect::<String>(), 16).unwrap();
                    (b as char, 4)
                }
                _ => return Err(format!("bad \\x escape in {s:?}")),
            },
            Some('t') => ('\t', 2),
            Some('n') => ('\n', 2),
            Some('r') => ('\r', 2),
            Some('\\') => ('\\', 2),
            Some(x) => return Err(format!("unknown escape \\{x} in {s:?}")),
            None => return Err(format!("trailing backslash in {s:?}")),
        };
        o.push(decoded);
        i += used;
    }
    Ok(o)
}

pub type Parts = [Vec<Entry>; 3];

pub fn split(entries: &[Entry]) -> Parts {
    let per = entries.len().div_ceil(3).max(1);
    let mut parts: Parts = Default::default();
    for (i, e) in entries.iter().enumerate() {
        parts[(i / per).min(2)].push(e.clone());
    }
    parts
}

pub fn render_parts(parts: &Parts) -> [String; 4] {
    let part = |rows: &[Entry]| tsv_text(HEADER, rows.iter().map(|e| vec![&e.id, &e.addr, &e.uk, &e.context, &e.speaker]));
    let ru = tsv_text(RU_HEADER, parts.iter().flatten().map(|e| vec![&e.id, &e.ru]));
    [part(&parts[0]), part(&parts[1]), part(&parts[2]), ru]
}

fn tsv_text<'a>(header: &str, rows: impl Iterator<Item = Vec<&'a String>>) -> String {
    let mut text = format!("{header}\n");
    for cells in rows {
        text.push_str(&cells.iter().map(|s| esc(s)).collect::<Vec<_>>().join("\t"));
        text.push('\n');
    }
    text
}

pub fn render(entries: &[Entry]) -> [String; 4] {
    render_parts(&split(entries))
}

pub fn parse(text: &str) -> Result<Vec<Entry>> {
    let tsv = |line: usize, message: String| CatalogueError::Tsv {
        file: String::new(),
        line,
        message,
    };
    let mut lines = text.lines();
    if lines.next() != Some(HEADER) {
        return Err(tsv(1, "missing or wrong header row".into()));
    }
    lines
        .enumerate()
        .map(|(n, l)| {
            let f = l
                .split('\t')
                .map(unesc)
                .collect::<std::result::Result<Vec<String>, String>>()
                .map_err(|m| tsv(n + 2, m))?;
            <[String; 5]>::try_from(f)
                .map(|[id, addr, uk, context, speaker]| Entry {
                    id,
                    addr,
                    ru: String::new(),
                    uk,
                    context,
                    speaker,
                })
                .map_err(|f| tsv(n + 2, format!("row has {} fields, want 5: {l:?}", f.len())))
        })
        .collect()
}

fn read_part(dir: &Path, name: &str) -> Result<Vec<Entry>> {
    let text = fs::read_to_string(dir.join(name)).map_err(|e| io_error(name, &e, ""))?;
    parse(&text).map_err(|e| e.with_file(name))
}

pub fn load(dir: &Path) -> Result<Vec<Entry>> {
    let mut parts: Parts = Default::default();
    for (part, name) in parts.iter_mut().zip(PART_NAMES) {
        *part = read_part(dir, name)?;
    }
    join_ru(dir, &mut parts)?;
    Ok(parts.concat())
}

pub fn load_public(dir: &Path) -> Result<Vec<Entry>> {
    PART_NAMES.iter().map(|name| read_part(dir, name)).collect::<Result<Vec<_>>>().map(|p| p.concat())
}

pub fn load_parts(dir: &Path) -> Result<Parts> {
    let mut parts: Parts = Default::default();
    for (part, name) in parts.iter_mut().zip(PART_NAMES) {
        if dir.join(name).exists() {
            *part = read_part(dir, name)?;
        }
    }
    if parts.iter().any(|p| !p.is_empty()) || dir.join(RU_PART).exists() {
        join_ru(dir, &mut parts)?;
    }
    Ok(parts)
}

pub fn parse_ru(text: &str) -> Result<Vec<(String, String)>> {
    let tsv = |line: usize, message: String| CatalogueError::Tsv { file: RU_PART.into(), line, message };
    let mut lines = text.lines();
    if lines.next() != Some(RU_HEADER) {
        return Err(tsv(1, "missing or wrong header row".into()));
    }
    lines
        .enumerate()
        .map(|(n, l)| {
            let f = l.split('\t').map(unesc).collect::<std::result::Result<Vec<String>, String>>().map_err(|m| tsv(n + 2, m))?;
            <[String; 2]>::try_from(f)
                .map(|[id, ru]| (id, ru))
                .map_err(|f| tsv(n + 2, format!("row has {} fields, want 2: {l:?}", f.len())))
        })
        .collect()
}

fn join_ru(dir: &Path, parts: &mut Parts) -> Result<()> {
    let text = fs::read_to_string(dir.join(RU_PART)).map_err(|e| io_error(RU_PART, &e, ""))?;
    let ru = parse_ru(&text)?;
    let (want, got) = (parts.iter().map(Vec::len).sum::<usize>(), ru.len());
    for (n, (e, (id, cell))) in parts.iter_mut().flatten().zip(ru).enumerate() {
        if e.id != id {
            return Err(CatalogueError::Tsv { file: RU_PART.into(), line: n + 2, message: format!("id {id:?}, want {:?}", e.id) });
        }
        e.ru = cell;
    }
    if want != got {
        return Err(CatalogueError::Io { path: RU_PART.into(), message: format!("{got} rows, want {want}, one per row of the parts") });
    }
    Ok(())
}

pub const REMAKE_PART: &str = "remake.tsv";
pub const REMAKE_PREFIX: &str = "rmk_";
pub const REMAKE_NONE: &str = "-";

pub fn load_remake(dir: &Path) -> Result<Vec<Entry>> {
    if dir.join(REMAKE_PART).exists() {
        read_part(dir, REMAKE_PART)
    } else {
        Ok(Vec::new())
    }
}

pub fn check_remake(remake: &[Entry], committed: &[Entry]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut seen = BTreeSet::new();
    for r in remake {
        if !r.id.starts_with(REMAKE_PREFIX) {
            problems.push(format!("{REMAKE_PART}: id {} does not start with {REMAKE_PREFIX}", r.id));
        }
        if r.addr != REMAKE_NONE {
            problems.push(format!("{REMAKE_PART}: {} has addr {:?}, want {REMAKE_NONE:?}", r.id, r.addr));
        }
        if r.uk.is_empty() {
            problems.push(format!("{REMAKE_PART}: {} has no uk", r.id));
        }
        if !seen.insert(r.id.as_str()) {
            problems.push(format!("{REMAKE_PART}: repeated id {}", r.id));
        }
    }
    for c in committed.iter().filter(|c| c.id.starts_with(REMAKE_PREFIX)) {
        problems.push(format!("{} is a remake-only id in a listing part; it belongs in {REMAKE_PART}", c.id));
    }
    problems
}

pub fn write(dir: &Path, parts: &Parts) -> Result<()> {
    let path = dir.to_string_lossy();
    fs::create_dir_all(dir).map_err(|e| io_error(&path, &e, ""))?;
    let texts = render_parts(parts);
    let files: Vec<(&str, &[u8])> = FILE_NAMES.iter().zip(&texts).map(|(name, text)| (*name, text.as_bytes())).collect();
    write_via_temp(dir, &files)
}

fn write_via_temp(dir: &Path, files: &[(&str, &[u8])]) -> Result<()> {
    let temp = |name: &str| dir.join(format!(".{name}.tmp"));
    for (i, (name, bytes)) in files.iter().enumerate() {
        let made = no_follow(fs::OpenOptions::new().write(true).create_new(true)).open(temp(name))
            .and_then(|mut f| f.write_all(bytes));
        if let Err(e) = made {
            files[..i].iter().for_each(|(n, _)| drop(fs::remove_file(temp(n))));
            return Err(io_error(name, &e, &format!(" (a leftover .{name}.tmp? remove it)")));
        }
    }
    for (name, _) in files {
        fs::rename(temp(name), dir.join(name)).map_err(|e| io_error(name, &e, ""))?;
    }
    Ok(())
}

fn no_follow(options: &mut fs::OpenOptions) -> &mut fs::OpenOptions {
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::custom_flags(options, FILE_FLAG_OPEN_REPARSE_POINT);
    options
}

#[cfg(windows)]
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;

fn holds_translation(c: &Entry, verbatim_uk: &str) -> bool {
    !c.speaker.is_empty() || (!c.uk.is_empty() && c.uk != verbatim_uk)
}

pub fn merge(committed: Parts, fresh: &[Entry]) -> Result<Parts> {
    if committed.iter().all(Vec::is_empty) {
        return Ok(split(fresh));
    }
    let (mut parts, seen) = reconcile(committed, fresh)?;
    insert_new(&mut parts, fresh, &seen);
    Ok(parts)
}

fn reconcile(committed: Parts, fresh: &[Entry]) -> Result<(Parts, BTreeSet<String>)> {
    let by_id: BTreeMap<&str, &Entry> = fresh.iter().map(|f| (f.id.as_str(), f)).collect();
    let (mut problems, mut seen) = (Vec::new(), BTreeSet::new());
    let mut parts: Parts = Default::default();
    for (p, rows) in committed.into_iter().enumerate() {
        for mut c in rows {
            if !seen.insert(c.id.clone()) {
                problems.push(format!("{}: repeated in the catalogue", c.id));
                continue;
            }
            let Some(f) = by_id.get(c.id.as_str()) else {
                if holds_translation(&c, "") {
                    problems.push(format!("{}: removed (no string reference any more) but holds a uk or speaker; ru {:?}", c.id, c.ru));
                }
                continue;
            };
            if (f.ru != c.ru || f.addr != c.addr) && holds_translation(&c, &f.uk) {
                let what = if f.ru != c.ru {
                    "the Russian text changed"
                } else {
                    "the address changed"
                };
                problems.push(format!(
                    "{}: {what} but the row holds a uk or speaker (addr {} / {}, ru {:?} / {:?})",
                    c.id, c.addr, f.addr, c.ru, f.ru
                ));
            }
            (c.ru, c.addr) = (f.ru.clone(), f.addr.clone());
            if !f.uk.is_empty() {
                c.uk = f.uk.clone();
            }
            parts[p].push(c);
        }
    }
    if problems.is_empty() {
        Ok((parts, seen))
    } else {
        Err(CatalogueError::Merge(problems))
    }
}

fn insert_new(parts: &mut Parts, fresh: &[Entry], seen: &BTreeSet<String>) {
    for (i, f) in fresh
        .iter()
        .enumerate()
        .filter(|(_, f)| !seen.contains(&f.id))
    {
        let at = i
            .checked_sub(1)
            .and_then(|j| {
                parts.iter().enumerate().find_map(|(p, rows)| {
                    rows.iter()
                        .position(|r| r.id == fresh[j].id)
                        .map(|k| (p, k + 1))
                })
            })
            .unwrap_or((0, 0));
        parts[at.0].insert(at.1, f.clone());
    }
}

pub fn check(fresh: &[Entry], committed: &[Entry]) -> Vec<String> {
    let by_id: BTreeMap<&str, &Entry> = fresh.iter().map(|f| (f.id.as_str(), f)).collect();
    let mut problems = Vec::new();
    let mut seen = BTreeSet::new();
    for c in committed {
        if !seen.insert(c.id.as_str()) {
            problems.push(format!("repeated id {}", c.id));
        }
        match by_id.get(c.id.as_str()) {
            None => problems.push(format!("unknown id {} (no string reference)", c.id)),
            Some(f) if f.ru != c.ru || f.addr != c.addr => problems.push(format!(
                "{} differs from the original (addr {} / {}, ru {:?} / {:?})",
                c.id, c.addr, f.addr, c.ru, f.ru
            )),
            Some(f) if !f.uk.is_empty() && f.uk != c.uk => problems.push(format!(
                "{} is a verbatim credit row and was altered (uk {:?}, want {:?})",
                c.id, c.uk, f.uk
            )),
            _ => {}
        }
    }
    for f in fresh {
        if !seen.contains(f.id.as_str()) {
            problems.push(format!("missing id {} ({} {:?})", f.id, f.addr, f.ru));
        }
    }
    problems
}


#[derive(Debug, PartialEq)]
pub struct GlossaryRow {
    pub english: String,
    pub ru: String,
    pub uk: String,
}

pub fn glossary(text: &str) -> Vec<GlossaryRow> {
    text.lines()
        .filter(|l| l.starts_with("| "))
        .map(|l| l.split('|').map(str::trim).collect::<Vec<_>>())
        .filter(|c| c.len() == 7 && c[1] != "Capability" && !c[1].starts_with("--"))
        .map(|c| GlossaryRow {
            english: c[2].into(),
            ru: c[3].into(),
            uk: c[4].into(),
        })
        .collect()
}

pub fn ds_caps(root: &Path) -> Result<BTreeMap<String, usize>> {
    let mut caps = BTreeMap::new();
    for t in ds_tables(&read(root, "spec/ds-typed-constants.md")?)? {
        if let DsLayout::PascalStrings { size } = t.layout {
            for k in 0..t.count {
                caps.insert(format!("ds_{:04x}", t.offset + k * t.stride), size);
            }
        }
    }
    Ok(caps)
}

fn marked(context: &str, mark: &str) -> bool {
    context.contains(&format!("[{mark}:"))
}

fn has_term(text: &str, term: &str) -> bool {
    text.match_indices(term).any(|(i, _)| {
        text[..i]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphabetic())
    })
}

fn stems(cell: &str) -> Vec<String> {
    cell.split(|c: char| !c.is_alphabetic() && c != '\'')
        .filter(|w| w.chars().count() >= 3)
        .map(|w| {
            let n = w.chars().count();
            w.chars().take(n.saturating_sub(2).max(3).min(n)).collect()
        })
        .collect()
}

const BOX_COLUMNS: usize = 74;

#[derive(Debug, Default, PartialEq)]
pub struct Lint {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

fn speaker_problem(r: &Entry) -> Option<String> {
    let ok = !r.speaker.trim().is_empty()
        && r.speaker
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == ' ' || c == '_');
    (!ok).then(|| {
        format!(
            "{}: speaker {:?} is empty or not `system`, `narrator` or an English role",
            r.id, r.speaker
        )
    })
}

fn stated_window(context: &str) -> Option<usize> {
    let after = &context[context.find("width:")? + "width:".len()..];
    let end = after.find("-column")?;
    let digits: String = after[..end]
        .chars()
        .rev()
        .take_while(char::is_ascii_digit)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    digits.parse::<usize>().ok().map(|n| n.min(80))
}

fn width_limit(r: &Entry, cap: Option<usize>) -> usize {
    if marked(&r.context, "no-fit") {
        cap.unwrap_or(usize::MAX)
    } else if let Some(w) = stated_window(&r.context) {
        w.max(cap.unwrap_or(0)).max(r.ru.chars().count())
    } else if marked(&r.context, "box74") || r.context.contains("MessageBox sizes itself") {
        BOX_COLUMNS.min(cap.unwrap_or(usize::MAX))
    } else {
        r.ru.chars().count().max(cap.unwrap_or(0))
    }
}

fn glossary_warnings(r: &Entry, gloss: &[GlossaryRow]) -> Vec<String> {
    if marked(&r.context, "term-exempt") {
        return Vec::new();
    }
    let (ru, uk) = (r.ru.to_lowercase(), r.uk.to_lowercase());
    gloss
        .iter()
        .filter_map(|g| {
            let term = g.ru.to_lowercase();
            let term = term.trim();
            let hit = term.chars().count() >= 3 && has_term(&ru, term);
            let lacks = stems(&g.uk.to_lowercase())
                .into_iter()
                .find(|s| !uk.contains(s.as_str()));
            hit.then_some(lacks).flatten().map(|s| {
                format!(
                    "{}: glossary term {:?} ({}) wants {:?}, uk {:?} has no {s:?}",
                    r.id, g.ru, g.english, g.uk, r.uk
                )
            })
        })
        .collect()
}

fn read_list(dir: &Path, name: &str) -> Result<String> {
    match fs::read_to_string(dir.join(name)) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        other => other.map_err(|e| io_error(name, &e, "")),
    }
}

pub fn width_exempt(dir: &Path) -> Result<BTreeSet<String>> {
    let text = read_list(dir, "width-exempt.tsv")?;
    Ok(text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split('\t').next().map(str::to_string))
        .collect())
}

pub fn public_problems(dir: &Path) -> Result<Vec<String>> {
    let committed = load_public(dir)?;
    let remake = load_remake(dir)?;
    let mut problems = check_remake(&remake, &committed);
    problems.extend(committed.iter().flat_map(text_problems));
    problems.extend(lint(&remake, &[], &BTreeMap::new(), &width_exempt(dir)?).errors);
    Ok(problems)
}

pub fn text_problems(r: &Entry) -> Vec<String> {
    let mut out = Vec::new();
    if !(r.uk.is_empty() && r.speaker.is_empty()) {
        out.extend(speaker_problem(r));
    }
    if !r.context.contains("verbatim") {
        if let Some(c) = r.uk.chars().find(|c| "ыэъёЫЭЪЁ".contains(*c)) {
            out.push(format!("{}: Russian letter {c:?} in uk {:?}", r.id, r.uk));
        }
    }
    if let Some(c) = r.context.chars().find(|c| "ыэъёЫЭЪЁ".contains(*c)) {
        out.push(format!("{}: Russian letter {c:?} in context {:?}; the original's text belongs in context-ru.tsv", r.id, r.context));
    }
    out
}

pub fn lint(
    rows: &[Entry],
    gloss: &[GlossaryRow],
    caps: &BTreeMap<String, usize>,
    exempt: &BTreeSet<String>,
) -> Lint {
    let mut out = Lint::default();
    for r in rows {
        out.errors.extend(text_problems(r));
        if r.uk.is_empty() {
            continue;
        }
        if r.uk == r.ru {
            continue;
        }
        let (n, cap) = (r.uk.chars().count(), caps.get(&r.id).copied());
        let limit = width_limit(r, cap);
        if exempt.contains(&r.id) {
            if n <= limit {
                out.errors
                    .push(format!("{}: listed in width-exempt.tsv but it fits", r.id));
            }
        } else if n > limit {
            out.errors.push(format!(
                "{}: uk is {n} characters, the limit is {limit} (ru {}; mark `[no-fit: reason]` or `[box74: reason]`)",
                r.id,
                r.ru.chars().count()
            ));
        }
        if n <= limit && cap.is_some_and(|c| n > c) {
            out.errors.push(format!(
                "{}: uk is {n} characters, over its string[{}]",
                r.id,
                cap.unwrap_or(0)
            ));
        }
        out.warnings.extend(glossary_warnings(r, gloss));
    }
    out
}


fn squash(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn fragments(line: &str) -> Vec<String> {
    let mut quoted = Vec::new();
    for (open, close) in [('`', '`'), ('\'', '\''), ('"', '"'), ('\u{ab}', '\u{bb}')] {
        let word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
        let mut rest = line;
        while let Some(i) = rest.char_indices().find_map(|(i, c)| {
            let before = rest[..i].chars().next_back();
            (c == open && !(open == '\'' && word(before))).then_some(i)
        }) {
            let after = &rest[i + open.len_utf8()..];
            let Some(j) = after.char_indices().find_map(|(j, c)| {
                let next = after[j + c.len_utf8()..].chars().next();
                (c == close && !(close == '\'' && word(next))).then_some(j)
            }) else {
                break;
            };
            quoted.push(&after[..j]);
            rest = &after[j + close.len_utf8()..];
        }
    }
    let mut out = Vec::new();
    for q in quoted {
        let mut text = q.to_string();
        while let (Some(a), Some(b)) = (text.find('<'), text.find('>')) {
            if a > b {
                break;
            }
            text.replace_range(a..=b, "\0");
        }
        let text = text.replace('\u{2026}', "\0").replace("...", "\0");
        for f in text.split(['\0', '"', '(', ')', '\'', '`', ':', '/', ',']) {
            let f = squash(f.trim_matches(|c: char| !c.is_alphanumeric()));
            let cyr = f
                .chars()
                .filter(|c| matches!(c, '\u{430}'..='\u{44f}' | '\u{451}'))
                .count();
            if cyr >= 4 {
                out.push(f);
            }
        }
    }
    out
}

pub fn note_problems(
    files: &[(String, String)],
    committed: &[Entry],
    allowed: &BTreeSet<String>,
) -> Vec<String> {
    let all: Vec<String> = committed.iter().map(|e| squash(&e.ru)).collect();
    let mut problems = Vec::new();
    for (name, text) in files {
        for (n, line) in text.lines().enumerate() {
            for f in fragments(line) {
                if !all.iter().any(|a| a.contains(&f)) && !allowed.contains(&f) {
                    problems.push(format!(
                        "{name}:{}: {f:?} is quoted as game text and is in no catalogue entry",
                        n + 1
                    ));
                }
            }
        }
    }
    problems
}

pub fn uncovered_ds_text(
    image: &[u8],
    committed: &[Entry],
    skip: &[(usize, usize)],
) -> Vec<String> {
    const END: usize = 0x1d10;
    let mut covered = vec![false; END];
    for (a, b) in skip {
        covered[*a..(*b).min(END)].fill(true);
    }
    for e in committed.iter().filter(|e| e.id.starts_with("ds_")) {
        let Ok(o) = usize::from_str_radix(&e.id[3..], 16) else {
            continue;
        };
        let n = e.ru.chars().count();
        let n = if e.context.contains("credit") && e.ru.chars().count() == 19 {
            n
        } else {
            n + 1
        };
        covered[o.min(END)..(o + n).min(END)].fill(true);
    }
    let letter = |b: u8| b.is_ascii_alphabetic() || matches!(b, 0x80..=0xaf | 0xe0..=0xf1);
    let (mut out, mut i) = (Vec::new(), 0);
    while i < END {
        let at = DS_BASE + i;
        if covered[i] || at >= image.len() || !letter(image[at]) {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < END && !covered[j] && DS_BASE + j < image.len() && letter(image[DS_BASE + j]) {
            j += 1;
        }
        if j - i >= 3 {
            out.push(format!(
                "DS:{i:04X} holds text outside the catalogue: {:?}",
                cp866(&image[DS_BASE + i..DS_BASE + j])
            ));
        }
        i = j;
    }
    out
}

pub const NON_TEXT_DS: [(usize, usize); 1] = [(0x1c54, 0x1cd2)];

pub fn complete(root: &Path, dir: &Path, committed: &[Entry]) -> Result<Vec<String>> {
    let decomp = root.join("re/decomp");
    let mut names: Vec<_> = fs::read_dir(&decomp)
        .map_err(|e| io_error("re/decomp", &e, ""))?
        .filter_map(|d| d.ok().map(|d| d.file_name().to_string_lossy().into_owned()))
        .filter(|n| n.starts_with("dc") && (n.ends_with(".notes.md") || n.ends_with(".pas")))
        .collect();
    names.sort();
    let files = names
        .iter()
        .map(|n| {
            Ok((
                format!("re/decomp/{n}"),
                read(root, &format!("re/decomp/{n}"))?,
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    let allowed: BTreeSet<String> = read_list(dir, "not-text.tsv")?
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split('\t').next())
        .map(|f| squash(f.trim_matches(|c: char| !c.is_alphanumeric())))
        .collect();
    let image = fs::read(root.join("re/image.bin"))
        .map_err(|e| io_error("re/image.bin", &e, " (an input is missing)"))?;
    let mut problems = note_problems(&files, committed, &allowed);
    problems.extend(uncovered_ds_text(&image, committed, &NON_TEXT_DS));
    Ok(problems)
}
