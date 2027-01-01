use crate::error::DemandError;
use crate::grid::{occupy_positions, Grid};
use crate::sha256::{hex32, sha256};
use std::fs;
use std::path::Path;

pub const OBSERVE_SHA256: &str = "02d13650a3bd5393a560970db3747b5033c93e7f68f4d7814ba8eae5650e4008";
pub const OBSERVE_ENV: &str = "HOLO_OBSERVE";
pub const TAPE_RECORDS: usize = 20736;
pub const RECORD_BYTES: usize = 40;
pub const SEEDS: usize = 4;
pub const TICKS: usize = 81;
pub const ENTITIES: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObserveRec {
    pub t: u64,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
}

#[derive(Clone, Debug)]
pub struct ObserveTape {
    records: Vec<ObserveRec>,
    digest: String,
}

impl ObserveTape {
    pub fn records(&self) -> &[ObserveRec] {
        &self.records
    }

    pub fn digest(&self) -> &str {
        &self.digest
    }

    pub fn positions(&self, seed: usize, tick: u64) -> Result<Vec<(f64, f64)>, DemandError> {
        if seed >= SEEDS || tick >= TICKS as u64 {
            return Err(DemandError::TapeIndex { seed, tick });
        }
        let base = seed * TICKS * ENTITIES + (tick as usize) * ENTITIES;
        let mut out = Vec::with_capacity(ENTITIES);
        for e in 0..ENTITIES {
            let r = self.records[base + e];
            out.push((r.x, r.y));
        }
        Ok(out)
    }

    pub fn fine_grid(&self, seed: usize, tick: u64) -> Result<Grid, DemandError> {
        occupy_positions(&self.positions(seed, tick)?)
    }
}

pub fn load_observe(path: impl AsRef<Path>) -> Result<ObserveTape, DemandError> {
    let path = path.as_ref();
    let bytes = fs::read(path).map_err(|_| DemandError::TapeIo {
        path: path.display().to_string(),
    })?;
    parse_observe(&bytes)
}

pub fn parse_observe(bytes: &[u8]) -> Result<ObserveTape, DemandError> {
    if bytes.len() != TAPE_RECORDS * RECORD_BYTES {
        return Err(DemandError::TapeLength { bytes: bytes.len() });
    }
    let digest = hex32(&sha256(bytes));
    if digest != OBSERVE_SHA256 {
        return Err(DemandError::TapeDigest {
            got: digest,
            expected: OBSERVE_SHA256.to_string(),
        });
    }
    let mut records = Vec::with_capacity(TAPE_RECORDS);
    for i in 0..TAPE_RECORDS {
        let o = i * RECORD_BYTES;
        let t = u64::from_le_bytes(bytes[o..o + 8].try_into().unwrap());
        let mut f = [0f64; 4];
        for (k, slot) in f.iter_mut().enumerate() {
            let b = o + 8 + k * 8;
            *slot = f64::from_bits(u64::from_le_bytes(bytes[b..b + 8].try_into().unwrap()));
        }
        records.push(ObserveRec {
            t,
            x: f[0],
            y: f[1],
            vx: f[2],
            vy: f[3],
        });
    }
    Ok(ObserveTape { records, digest })
}
