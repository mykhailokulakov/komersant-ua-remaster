//! Reader for `COMERSnn.REC` (layout in `spec/formats.md`, section .REC).

use encoding_rs::IBM866;

pub const RECORD_SIZE: usize = 44;
pub const RECORD_COUNT: usize = 15;
pub const FILE_SIZE: usize = RECORD_SIZE * RECORD_COUNT;

#[derive(Debug, PartialEq)]
pub struct Row {
    pub name: String,
    /// Real48 raw bytes: ГРОБЛИ (grobl) at 0x0B, ЗЕМЛЯ (land) at 0x11, НЕФТЬ (oil) at 0x17.
    pub grobl: [u8; 6],
    pub land: [u8; 6],
    pub oil: [u8; 6],
    /// ВРЕМЯ, LongInt at 0x1D.
    pub time: i32,
    /// ИТОГО, Word at 0x21, the key the table is sorted on (descending).
    pub score: u16,
    pub date: String,
}

#[derive(Debug, PartialEq)]
pub enum RecError {
    BadSize(usize),
    BadStringLength {
        record: usize,
        field: &'static str,
        len: u8,
    },
}

/// Turbo Pascal `string[max]` at the start of `field`: length byte, then text; the rest is leftover.
fn pascal_string(
    field: &[u8],
    max: u8,
    record: usize,
    name: &'static str,
) -> Result<String, RecError> {
    let len = field[0];
    if len > max {
        return Err(RecError::BadStringLength {
            record,
            field: name,
            len,
        });
    }
    let text = IBM866.decode_without_bom_handling(&field[1..=len as usize]).0;
    Ok(printable::glyphs(&text)) // no control byte reaches a terminal (KOM-90 F3)
}

/// The 15 rows of a 660-byte file, in file order.
pub fn parse(bytes: &[u8]) -> Result<[Row; RECORD_COUNT], RecError> {
    if bytes.len() != FILE_SIZE {
        return Err(RecError::BadSize(bytes.len()));
    }
    let rows = bytes
        .as_chunks::<RECORD_SIZE>()
        .0
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let real = |at: usize| <[u8; 6]>::try_from(&r[at..at + 6]).unwrap();
            Ok(Row {
                name: pascal_string(&r[0..11], 10, i, "name")?,
                grobl: real(0x0B),
                land: real(0x11),
                oil: real(0x17),
                time: i32::from_le_bytes(r[0x1D..0x21].try_into().unwrap()),
                score: u16::from_le_bytes(r[0x21..0x23].try_into().unwrap()),
                date: pascal_string(&r[0x23..0x2C], 8, i, "date")?,
            })
        })
        .collect::<Result<Vec<Row>, RecError>>()?;
    Ok(rows.try_into().expect("660 bytes are 15 records"))
}
