//! String extractor and catalogue check (`standards` S6, KOM-20, KOM-48).
//! Reads `re/image.bin`, `re/segments.tsv`, `re/procs.tsv` (made by `tools/regen.sh`) and
//! `spec/ds-typed-constants.md`, relative to the repository root.

use encoding_rs::IBM866;
use std::{collections::BTreeMap, collections::BTreeSet, fmt, fs, io::Write, path::Path};

pub const DS_BASE: usize = 0x16290;
// The code segments `tools/annotate.py` lists (its CODE_SEGS), and the 0AB6 text-screen image that is data (its DATA_FROM).
const CODE_SEGS: [usize; 5] = [0x0000, 0x05d0, 0x0ab6, 0x0db6, 0x13f2];
const DATA_FROM: [(usize, usize); 1] = [(0x0ab6, 0x205b)];
/// `mov di,imm16 / push cs / push di`: opcode, then (after the 2 operand bytes) the two push opcodes.
const MOV_DI: u8 = 0xbf;
const PUSH_CS_DI: [u8; 2] = [0x0e, 0x57];
/// `lcall 1462:xxxx` to a `System.Set*` routine (SetLoad, SetEmpty, SetAdd, SetStore, SetIn, SetUnion, offsets as in
/// `re/symbols.tsv`): a literal pushed just before it is a Pascal set, not text (R12, R16).
pub const SET_ROUTINE_OFFSETS: [u16; 6] = [0x0530, 0x055a, 0x0569, 0x05be, 0x05de, 0x05ff];
const SYSTEM_SEGMENT: [u8; 2] = [0x62, 0x14];

fn is_set_call(bytes: Option<&[u8]>) -> bool {
    bytes.is_some_and(|b| {
        b[0] == 0x9a
            && b[3..5] == SYSTEM_SEGMENT
            && SET_ROUTINE_OFFSETS.contains(&u16::from_le_bytes([b[1], b[2]]))
    })
}

/// The call that consumes the operand pushed at `site`: right after it, or after `mov ax,imm16 / push ax` (SetLoad's length word).
fn operand_is_set(image: &[u8], site: usize) -> bool {
    is_set_call(image.get(site + 5..site + 10))
        || (image.get(site + 5) == Some(&0xb8)
            && image.get(site + 8) == Some(&0x50)
            && is_set_call(image.get(site + 9..site + 14)))
}
/// Credit rows whose text is a label of the credit screen, not credit text: translated, not verbatim.
const CREDIT_LABEL_IDS: [&str; 1] = ["ds_0354"];
/// Verbatim credit rows whose Ukrainian writes the city the Ukrainian way, «КИЕВ» as «КИЇВ», the width unchanged (R32).
const KYIV_IDS: [&str; 1] = ["ds_038d"];
pub const HEADER: &str = "id\taddr\tru\tuk\tcontext\tspeaker";
pub const PART_NAMES: [&str; 3] = ["part1.tsv", "part2.tsv", "part3.tsv"];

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
    fs::read_to_string(root.join(rel)).map_err(|e| io_error(rel, &e, " (run tools/regen.sh)"))
}

fn tsv_error(file: &str, line: usize, message: String) -> CatalogueError {
    CatalogueError::Tsv {
        file: file.into(),
        line,
        message,
    }
}

/// Rows of a `re/*.tsv` file with their line numbers; blank and `#` lines are skipped.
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

/// Inline literals referenced as `mov di,ofs / push cs / push di` in one segment: `(literal linear address, referencing sites)`.
/// `procs` are the procedure starts (linear); a literal that would swallow one is a false match and is dropped.
/// A literal used as a `System.Set*` operand at any site is a Pascal set, not text, and is not returned (R12).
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
    // Walk as annotate.py does: a literal inside another literal or inside a run of zeros is never reached.
    let stops: BTreeSet<usize> = found.keys().chain(procs.iter()).copied().collect();
    let mut out = Vec::new();
    let mut pc = start;
    while pc <= cend {
        if let Some(sites) = found.get(&pc) {
            // any site: the compiler pools equal constants, so `05D0:0CF7` is a set that one site also reads as an empty string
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

/// Every `mov di,ofs / push cs / push di` of a segment: literal address to its sites, and the sites that are `System.Set*` operands.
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
    /// `string[size]` elements: a length byte, then the text.
    PascalStrings { size: usize },
    /// Rows of `width` bytes stored encoded: character = byte + column (1-based).
    EncodedRows { width: usize },
}

/// One string table of `spec/ds-typed-constants.md`.
#[derive(Debug, PartialEq)]
pub struct DsTable {
    pub offset: usize,
    pub layout: DsLayout,
    pub stride: usize,
    pub count: usize,
    pub context: String,
    /// The spec says the table is credit text "kept verbatim": its Ukrainian is the Russian, unaltered (S6, Value 2).
    pub verbatim: bool,
    pub line: usize,
}

/// A procedure token of a "Used by" line: `MAIN`, `U` and four hex digits, optionally followed by `.proc_` and four hex digits.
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

/// The procedures that reference a literal, in order of first reference, as one context string.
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

/// The text of the table element at DS offset `o`, or `None` when it lies outside the image or is longer than its type.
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
                    e.uk = e.ru.replace("КИЕВ", "КИЇВ");
                } else if !label {
                    e.uk = e.ru.clone();
                }
            }
            out.push(e);
        }
    }
    Ok(out)
}

/// The 80x25 text-screen image at `0AB6:205B` (`char, attribute` pairs, DR-1 F3, `re/decomp/dc9.notes.md`).
const SCREEN_IMAGE: (usize, usize, usize) = (0x0ab6, 0x205b, 4000);

/// The rows of the screen image that hold letters: the image is block art, and only these rows are text.
/// Its text is the publisher's banner "CONTRACT HOUSE", a name, so the entry is verbatim (`uk` = `ru`, Value 2).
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

/// The file the screen image is kept in, next to the catalogue parts (KOM-232): the whole picture as data, for the terminal
/// adapter. Its one row of letters is also the entry `img_0ab6_205b`, so that text goes through the catalogue.
pub const SCREEN_IMAGE_FILE: &str = "img_0ab6_205b.bin";

/// The 4000 bytes of the screen image in `image`.
fn screen_image(image: &[u8]) -> Result<&[u8]> {
    let (seg, off, len) = SCREEN_IMAGE;
    let at = seg * 16 + off;
    image.get(at..at + len).ok_or_else(|| CatalogueError::Io {
        path: "re/image.bin".into(),
        message: format!("screen image {seg:04X}:{off:04X} runs past the image"),
    })
}

fn read_image(root: &Path) -> Result<Vec<u8>> {
    fs::read(root.join("re/image.bin")).map_err(|e| io_error("re/image.bin", &e, " (run tools/regen.sh)"))
}

/// Writes `SCREEN_IMAGE_FILE` into `dir` from `re/image.bin`.
pub fn write_screen_image(root: &Path, dir: &Path) -> Result<()> {
    let image = read_image(root)?;
    fs::write(dir.join(SCREEN_IMAGE_FILE), screen_image(&image)?).map_err(|e| io_error(SCREEN_IMAGE_FILE, &e, ""))
}

/// `SCREEN_IMAGE_FILE` in `dir` against `re/image.bin`: one problem when it is missing or differs.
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

/// The two NUL-terminated texts of the System unit's runtime-error line (`System.Halt`, `re/decomp/rtl.md`).
const RUNTIME_ERROR: &[u8] = b"Runtime error \0 at \0";

fn rtl_entries(root: &Path, image: &[u8]) -> Result<Vec<Entry>> {
    let file = "re/segments.tsv";
    let text = read(root, file)?;
    let rows = tsv_rows(&text);
    // a root without a SYSTEM segment (a synthetic one) has no such text; the real tree's test requires both entries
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

/// Inverse of `esc`; a malformed escape (short or non-hex `\x`, unknown `\` escape, trailing `\`) is an error.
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

/// Entries split by position, `ceil(n/3)` rows each: the initial layout, before any merge.
pub fn split(entries: &[Entry]) -> Parts {
    let per = entries.len().div_ceil(3).max(1);
    let mut parts: Parts = Default::default();
    for (i, e) in entries.iter().enumerate() {
        parts[(i / per).min(2)].push(e.clone());
    }
    parts
}

pub fn render_parts(parts: &Parts) -> [String; 3] {
    std::array::from_fn(|p| {
        let mut text = format!("{HEADER}\n");
        for e in &parts[p] {
            text.push_str(
                &[&e.id, &e.addr, &e.ru, &e.uk, &e.context, &e.speaker]
                    .map(|s| esc(s))
                    .join("\t"),
            );
            text.push('\n');
        }
        text
    })
}

/// Three named files' contents for a fresh catalogue.
pub fn render(entries: &[Entry]) -> [String; 3] {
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
            <[String; 6]>::try_from(f)
                .map(|[id, addr, ru, uk, context, speaker]| Entry {
                    id,
                    addr,
                    ru,
                    uk,
                    context,
                    speaker,
                })
                .map_err(|f| tsv(n + 2, format!("row has {} fields, want 6: {l:?}", f.len())))
        })
        .collect()
}

fn read_part(dir: &Path, name: &str) -> Result<Vec<Entry>> {
    let text = fs::read_to_string(dir.join(name)).map_err(|e| io_error(name, &e, ""))?;
    parse(&text).map_err(|e| e.with_file(name))
}

pub fn load(dir: &Path) -> Result<Vec<Entry>> {
    let mut all = Vec::new();
    for name in PART_NAMES {
        all.extend(read_part(dir, name)?);
    }
    Ok(all)
}

/// The committed parts; a part file that does not exist yet is empty.
pub fn load_parts(dir: &Path) -> Result<Parts> {
    let mut parts: Parts = Default::default();
    for (part, name) in parts.iter_mut().zip(PART_NAMES) {
        if dir.join(name).exists() {
            *part = read_part(dir, name)?;
        }
    }
    Ok(parts)
}

/// The remake-only part: text the original never had, for departures (R42 addendum 2). Its rows have no listing reference.
pub const REMAKE_PART: &str = "remake.tsv";
/// The id prefix of a remake-only row, and the `addr` and `ru` such a row carries.
pub const REMAKE_PREFIX: &str = "rmk_";
pub const REMAKE_NONE: &str = "-";

/// The remake-only rows; a missing file is none.
pub fn load_remake(dir: &Path) -> Result<Vec<Entry>> {
    if dir.join(REMAKE_PART).exists() {
        read_part(dir, REMAKE_PART)
    } else {
        Ok(Vec::new())
    }
}

/// Problems of the remake-only rows, which are not compared with the listings: an id without `rmk_`, an `addr` or `ru`
/// other than `-`, an empty `uk`, an id repeated in the part, and an `rmk_` id in the listing parts.
pub fn check_remake(remake: &[Entry], committed: &[Entry]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut seen = BTreeSet::new();
    for r in remake {
        if !r.id.starts_with(REMAKE_PREFIX) {
            problems.push(format!("{REMAKE_PART}: id {} does not start with {REMAKE_PREFIX}", r.id));
        }
        if r.addr != REMAKE_NONE || r.ru != REMAKE_NONE {
            problems.push(format!(
                "{REMAKE_PART}: {} has addr {:?} and ru {:?}, want {REMAKE_NONE:?}",
                r.id, r.addr, r.ru
            ));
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

/// Writes the three part files all-or-nothing: each goes to a temporary file first, then all three are renamed.
pub fn write(dir: &Path, parts: &Parts) -> Result<()> {
    let path = dir.to_string_lossy();
    fs::create_dir_all(dir).map_err(|e| io_error(&path, &e, ""))?;
    let temp = |name: &str| dir.join(format!(".{name}.tmp"));
    for (name, text) in PART_NAMES.iter().zip(render_parts(parts)) {
        // create_new (O_EXCL) never follows a link already at the temp name (hunt-5 F7)
        let made = fs::OpenOptions::new().write(true).create_new(true).open(temp(name))
            .and_then(|mut f| f.write_all(text.as_bytes()));
        if let Err(e) = made {
            PART_NAMES.iter().take_while(|n| **n != *name).for_each(|n| drop(fs::remove_file(temp(n))));
            return Err(io_error(name, &e, " (a leftover .part*.tmp? remove it)"));
        }
    }
    for name in PART_NAMES {
        fs::rename(temp(name), dir.join(name)).map_err(|e| io_error(name, &e, ""))?;
    }
    Ok(())
}

/// A row holds work of a person when it has a speaker or a Ukrainian text that is not the verbatim one.
fn holds_translation(c: &Entry, verbatim_uk: &str) -> bool {
    !c.speaker.is_empty() || (!c.uk.is_empty() && c.uk != verbatim_uk)
}

/// Merge a fresh extraction into the committed parts by id (KOM-48). Every existing row keeps its part and position
/// and its uk, speaker and context. A new id is inserted after its predecessor in the fresh extraction, in that row's part.
/// A removed id, or one whose Russian text or address changed, is dropped or refreshed when it holds no translation;
/// when it does, nothing is merged and the error names each such id. A verbatim row (fresh `uk` not empty) takes its `uk` from the fresh one.
pub fn merge(committed: Parts, fresh: &[Entry]) -> Result<Parts> {
    if committed.iter().all(Vec::is_empty) {
        return Ok(split(fresh));
    }
    let (mut parts, seen) = reconcile(committed, fresh)?;
    insert_new(&mut parts, fresh, &seen);
    Ok(parts)
}

/// Committed rows against the fresh ones: drops, refreshes, or collects a refusal for each row that changed.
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
                // a removed id has no expected verbatim text: any uk it holds, even one equal to its ru, is a person's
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

/// Each fresh id not yet committed goes right after its predecessor in the fresh order, in that row's part.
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

/// Problems found comparing a committed catalogue with a fresh extraction: a missing id, an unknown or repeated id,
/// a changed Russian text or address, an altered verbatim (credit) row. Other Ukrainian, context and speaker are the translators' and are not compared.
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

// ---- Translation lint (S6.2, S6.4 of KOM-31) -------------------------------------------------------------------

/// A row of `spec/glossary.md`.
#[derive(Debug, PartialEq)]
pub struct GlossaryRow {
    pub english: String,
    pub ru: String,
    pub uk: String,
}

/// The rows of the glossary table (`| capability | English | Russian | Ukrainian | source |`).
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

/// `string[N]` limit of every DS table element, by catalogue id.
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

/// A context mark that exempts a row from one rule, with the reason after it: `[no-fit: reason]`, `[term-exempt: reason]`.
fn marked(context: &str, mark: &str) -> bool {
    context.contains(&format!("[{mark}:"))
}

/// True when `term` (lower case) occurs in `text` (lower case) starting at a word start.
fn has_term(text: &str, term: &str) -> bool {
    text.match_indices(term).any(|(i, _)| {
        text[..i]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphabetic())
    })
}

/// The leading letters of each word of a Ukrainian glossary cell: inflection changes the end, not the start.
fn stems(cell: &str) -> Vec<String> {
    cell.split(|c: char| !c.is_alphabetic() && c != '\'')
        .filter(|w| w.chars().count() >= 3)
        .map(|w| {
            let n = w.chars().count();
            w.chars().take(n.saturating_sub(2).max(3).min(n)).collect()
        })
        .collect()
}

/// Widest line a self-sizing message box takes (`proc_0909`, `re/decomp/dc10.notes.md`).
const BOX_COLUMNS: usize = 74;

/// Result of the lint: `errors` fail `check`, `warnings` are printed only.
#[derive(Debug, Default, PartialEq)]
pub struct Lint {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// S: a speaker is not empty and is ASCII letters, digits, spaces and `_`: `system`, `narrator` or an English role.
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

/// The width a translator states for the window of a row: the number before "-column" after "width:" in the context
/// ("width: inside the 75-column casino window"), at most the 80 columns of the screen.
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

/// W: the longest `uk` a row may have. A `[no-fit: reason]` row has no limit of its own (a DS element keeps its `string[N]`);
/// a row whose context states its window (`width: inside the N-column window`) has N;
/// a row in a self-sizing message box (`[box74: reason]`, or the phrase "MessageBox sizes itself") has `BOX_COLUMNS`;
/// any other row has `max(len(ru), N)`, where `N` is the `string[N]` of a DS element.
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

/// G: for each glossary term that starts a word of `ru`, the glossary Ukrainian words (by their stems) that `uk` lacks.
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

/// A list file of the catalogue directory; a file that does not exist is an empty list.
fn read_list(dir: &Path, name: &str) -> Result<String> {
    match fs::read_to_string(dir.join(name)) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        other => other.map_err(|e| io_error(name, &e, "")),
    }
}

/// `spec/catalogue/width-exempt.tsv` (`id<TAB>reason`): rows whose width is checked by hand, each with its reason.
/// An id there whose row fits is an error, so the list cannot go stale.
pub fn width_exempt(dir: &Path) -> Result<BTreeSet<String>> {
    let text = read_list(dir, "width-exempt.tsv")?;
    Ok(text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split('\t').next().map(str::to_string))
        .collect())
}

/// Lint of the catalogue rows. Errors: S (speaker), U (no ы э ъ ё in `uk`, except in a row whose context says verbatim),
/// W (width, see `width_limit`; a row whose `uk` is its `ru` is exempt). Warnings: G, a glossary term of `ru` whose Ukrainian
/// is not in `uk`; it compares word starts, so a person reads each hit and `[term-exempt: reason]` silences one.
pub fn lint(
    rows: &[Entry],
    gloss: &[GlossaryRow],
    caps: &BTreeMap<String, usize>,
    exempt: &BTreeSet<String>,
) -> Lint {
    let mut out = Lint::default();
    for r in rows {
        // a row not yet translated has neither a speaker nor a Ukrainian text
        if !(r.uk.is_empty() && r.speaker.is_empty()) {
            out.errors.extend(speaker_problem(r));
        }
        if r.uk.is_empty() {
            continue;
        }
        if !r.context.contains("verbatim") {
            if let Some(c) = r.uk.chars().find(|c| "ыэъёЫЭЪЁ".contains(*c)) {
                out.errors
                    .push(format!("{}: Russian letter {c:?} in uk {:?}", r.id, r.uk));
            }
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

// ---- Completeness (S6.4) ----------------------------------------------------------------------------------------

fn squash(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Quoted Russian fragments of a note or listing line, cut at placeholders and at code punctuation, with at least four Cyrillic letters.
/// Known limits of the apostrophe rule: a quote glued to a word (`x'Строка' y`, `5'Строка'`, `'Строка'ы`) loses its mark silently, and an English contraction inside a quote (`'I don't know Строка'`) cuts it early.
fn fragments(line: &str) -> Vec<String> {
    let mut quoted = Vec::new();
    for (open, close) in [('`', '`'), ('\'', '\''), ('"', '"'), ('\u{ab}', '\u{bb}')] {
        // an apostrophe is a quote mark only after a non-alphanumeric (opening) or before one (closing): not in "player's" or "players' "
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

/// Fragments of `files` (name, text) that are in no catalogue `ru` and not in `allowed` (`spec/catalogue/not-text.tsv`).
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

/// Runs of three or more CP866 letters in the typed-constant region `DS:0000..DS:1D0F` that no catalogue `ds_` entry covers.
/// `skip` are the non-text tables (Real48 values look like letters).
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
        // a Pascal element holds its length byte too; the encoded credit rows (as wide as their text) have none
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

/// The non-text typed-constant tables of `spec/ds-typed-constants.md`: `note_freq` and `semitone_ratio` (Real48).
pub const NON_TEXT_DS: [(usize, usize); 1] = [(0x1c54, 0x1cd2)];

/// S6.4 completeness beyond `check`: quoted game text in the decompile notes and listings, and text in the typed-constant region.
/// Reads `re/decomp/dc*.notes.md`, `re/decomp/dc*.pas`, `spec/catalogue/not-text.tsv` (`fragment<TAB>reason`) and `re/image.bin`.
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
        .map_err(|e| io_error("re/image.bin", &e, " (run tools/regen.sh)"))?;
    let mut problems = note_problems(&files, committed, &allowed);
    problems.extend(uncovered_ds_text(&image, committed, &NON_TEXT_DS));
    Ok(problems)
}
