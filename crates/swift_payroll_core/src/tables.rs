//! Reference tables: an authority's printed table (income tax per pay band, say) kept as a CSV beside a rule
//! pack. The pack declares it in `reference_tables`; the engine reads and checks it, and the formula can read
//! it with `lookup(pay, table)`, so the authority's own figure comes out, edge rows included.

use std::collections::BTreeMap;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

/// How a pack's formula is checked against a reference table (`check-rules`, and the pay-run gate).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct TableCheck {
    /// The pack input that gets each row's upper limit (`taxable`).
    pub input: String,
    /// A value for every other input (`{"periods_per_year": 12}`).
    #[serde(default)]
    pub inputs: BTreeMap<String, Json>,
    /// The choice per option the check runs with (the way of working it out that should match the table).
    #[serde(default)]
    pub options: BTreeMap<String, String>,
    /// The most a row may differ by, as decimal text. The pack states it; the application never does.
    pub tolerance: String,
    /// Whether the application refuses to approve pay that differs from the table (the pay-run gate). Off until the
    /// people responsible have confirmed which way of working it out the law requires.
    #[serde(default)]
    pub enforce: bool,
    /// Rows known to differ, by the row's upper limit, each with why (shown, and not counted as a failure).
    #[serde(default)]
    pub known_differences: BTreeMap<String, String>,
}

/// A table the pack declares in `reference_tables`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct TableDecl {
    /// The CSV, relative to the pack's folder.
    pub file: String,
    /// The CSV's header: `["from", "to", <the value's name>]`.
    pub columns: Vec<String>,
    /// Where the authority prints it, relative to the rules repository's `sources/` folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_ref: Option<String>,
    /// How the pack's own formula is checked against it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check: Option<TableCheck>,
}

/// A reference table, read and checked: rows from 0 up with no gap and no overlap.
#[derive(Debug, Clone, PartialEq)]
pub struct ReferenceTable {
    /// `(from, to, value)` per row; a row covers the amounts above `from - 0.01` up to `to`.
    pub rows: Vec<(Decimal, Decimal, Decimal)>,
    /// SHA-256 of the file's bytes, in hex: what a payslip records to say which table it used.
    pub sha256: String,
}

impl ReferenceTable {
    /// Read a table from the bytes of its CSV. `columns` is what the header must be.
    pub fn parse(bytes: &[u8], columns: &[String]) -> Result<Self, String> {
        let text = std::str::from_utf8(bytes).map_err(|_| "the table is not UTF-8 text".to_string())?;
        let mut lines = text.lines();
        let header: Vec<&str> = lines.next().ok_or("the table is empty")?.split(',').map(str::trim).collect();
        if columns.len() != 3 || header != columns.iter().map(String::as_str).collect::<Vec<_>>() {
            return Err(format!("the header is `{}`, the pack declares `{}` (three columns: from, to, value)", header.join(","), columns.join(",")));
        }
        let mut rows: Vec<(Decimal, Decimal, Decimal)> = Vec::new();
        let step = Decimal::new(1, 2);
        for (number, line) in lines.enumerate().map(|(i, l)| (i + 2, l)) {
            if line.trim().is_empty() {
                continue;
            }
            let cells: Vec<&str> = line.split(',').map(str::trim).collect();
            let [from, to, value] = cells.as_slice() else { return Err(format!("line {number}: expected three columns")) };
            let read = |cell: &str| Decimal::from_str_exact(cell).map_err(|_| format!("line {number}: `{cell}` is not a number"));
            let (from, to, value) = (read(from)?, read(to)?, read(value)?);
            if to < from {
                return Err(format!("line {number}: the row ends ({to}) before it starts ({from})"));
            }
            match rows.last() {
                None if !from.is_zero() => return Err(format!("line {number}: the table starts at {from}, not 0")),
                Some(&(_, previous_to, previous_value)) => {
                    if from != previous_to + step {
                        return Err(format!("line {number}: a gap or overlap: the row before ends at {previous_to}, this one starts at {from}"));
                    }
                    if value < previous_value {
                        return Err(format!("line {number}: the value falls from {previous_value} to {value}"));
                    }
                }
                None => {}
            }
            rows.push((from, to, value));
        }
        if rows.is_empty() {
            return Err("the table has no rows".to_string());
        }
        Ok(Self { rows, sha256: sha256_hex(bytes) })
    }

    /// The rows as the expression language's `lookup` reads them: `[[upper, value], ...]`.
    pub fn as_value(&self) -> swift_payroll_expr::Value {
        use swift_payroll_expr::Value;
        Value::List(self.rows.iter().map(|&(_, to, value)| Value::List(vec![Value::Num(to), Value::Num(value)])).collect())
    }

    /// The same rows as JSON, for a structure's constants.
    pub fn as_json(&self) -> Json {
        let number = |d: Decimal| serde_json::from_str::<Json>(&d.to_string()).unwrap_or(Json::Null);
        Json::Array(self.rows.iter().map(|&(_, to, value)| Json::Array(vec![number(to), number(value)])).collect())
    }
}

/// SHA-256 of `data`, as lower-case hex (FIPS 180-4).
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3,
        0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
        0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
        0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for block in message.chunks(64) {
        let mut w = [0u32; 64];
        for (i, word) in block.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for (slot, part) in h.iter_mut().zip(v) {
            *slot = slot.wrapping_add(part);
        }
    }
    h.iter().map(|word| format!("{word:08x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn columns() -> Vec<String> {
        ["from", "to", "tax"].map(String::from).to_vec()
    }

    #[test]
    fn sha256_matches_the_standard_vectors() {
        assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn a_table_with_a_gap_an_overlap_a_late_start_or_a_falling_value_is_refused() {
        let ok = "from,to,tax\n0.00,3000.00,0.00\n3000.01,3005.00,0.25\n";
        assert_eq!(ReferenceTable::parse(ok.as_bytes(), &columns()).unwrap().rows.len(), 2);
        for bad in [
            "from,to,tax\n0.00,3000.00,0.00\n3000.02,3005.00,0.25\n",
            "from,to,tax\n0.00,3000.00,0.00\n3000.00,3005.00,0.25\n",
            "from,to,tax\n1.00,3000.00,0.00\n",
            "from,to,tax\n0.00,3000.00,1.00\n3000.01,3005.00,0.25\n",
            "from,to,tax\n",
            "from,upto,tax\n0.00,3000.00,0.00\n",
        ] {
            assert!(ReferenceTable::parse(bad.as_bytes(), &columns()).is_err(), "{bad}");
        }
    }
}
