use crate::demand::{EDGE_RULE, RULE_OCCUPANCY_BOUNDARY_4};
use crate::error::DemandError;
use crate::sha256::{hex32, sha256};

/// Canonical demand receipt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DemandReceipt {
    pub tick: u64,
    pub rule: String,
    pub edge: String,
    pub cells: Vec<u32>,
    pub digest: String,
    pub canonical: Vec<u8>,
}

/// Canonical demand bytes:
///
/// - magic `refine-demand-v1\0`
/// - rule name as `u16` LE length, then UTF-8
/// - edge rule as `u16` LE length, then UTF-8
/// - tick as `u64` LE
/// - grid side as `u32` LE
/// - count as `u32` LE
/// - each cell index as `u32` LE, strictly increasing
pub fn canonical_demand_bytes(
    tick: u64,
    rule: &str,
    edge: &str,
    grid_side: u32,
    cells: &[u32],
) -> Result<Vec<u8>, DemandError> {
    for w in cells.windows(2) {
        if w[0] >= w[1] {
            return Err(DemandError::DemandNotCanonical);
        }
    }
    let mut out = Vec::new();
    out.extend_from_slice(b"refine-demand-v1\0");
    write_str(&mut out, rule);
    write_str(&mut out, edge);
    out.extend_from_slice(&tick.to_le_bytes());
    out.extend_from_slice(&grid_side.to_le_bytes());
    out.extend_from_slice(&(cells.len() as u32).to_le_bytes());
    for c in cells {
        out.extend_from_slice(&c.to_le_bytes());
    }
    Ok(out)
}

fn write_str(out: &mut Vec<u8>, s: &str) {
    let bytes = s.as_bytes();
    out.extend_from_slice(&(bytes.len() as u16).to_le_bytes());
    out.extend_from_slice(bytes);
}

/// Receipt an occupancy-boundary demand set.
pub fn receipt_demand(
    tick: u64,
    grid_side: u32,
    cells: &[u32],
) -> Result<DemandReceipt, DemandError> {
    let canonical = canonical_demand_bytes(
        tick,
        RULE_OCCUPANCY_BOUNDARY_4,
        EDGE_RULE,
        grid_side,
        cells,
    )?;
    let digest = hex32(&sha256(&canonical));
    Ok(DemandReceipt {
        tick,
        rule: RULE_OCCUPANCY_BOUNDARY_4.to_string(),
        edge: EDGE_RULE.to_string(),
        cells: cells.to_vec(),
        digest,
        canonical,
    })
}
