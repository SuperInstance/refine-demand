# refine-demand agent contract

## Call

```rust
occupancy_boundary_demand(grid) -> Result<Vec<u32>, DemandError>
refine_from_boundary(fine, tick) -> Result<RefineRecord, DemandError>
check_named_equals_refined(demand, tiles) -> Result<(), DemandError>
receipt_demand(tick, grid_side, cells) -> Result<DemandReceipt, DemandError>
load_observe(path) -> Result<ObserveTape, DemandError>
```

- Demand rule name is `occupancy-boundary-4`.
- Edge rule is `torus`.
- Tiles are fine cell indices.

## Success

`RefineRecord` names the coarse hull, the demand indices, tile states, refined fine values, and the receipt.

The receipt names tick, rule, cell indices, and SHA-256 of the canonical demand bytes.

## Failure

| Reason | When |
|---|---|
| `NamedCoarse` | A named tile stayed coarse. |
| `UnnamedRefined` | An unnamed tile was refined. |
| `DemandNotCanonical` | Demand indices are not strictly increasing. |
| `TapeDigest` | Observe SHA-256 does not match. |
| `IndexOutOfRange` | A demand index is outside the grid. |

No silent refine of unnamed tiles.

## Invariants

- Start coarse.
- Refine only demanded tiles.
- Unnamed tiles stay coarse.
- Every refined tile is named, every named tile is refined.
- Occupancy-boundary demand is not defined as the occupied-cell set.
- Missing neighbors count as boundary.

## Out of scope

T-minus scheduling, GPU work, NVFP4, drawing, and proof.

## Does not prove

A coarse OR hull is a conservative view, not a proof.

A demand-set equality is not a t-minus policy by itself.

A successful refine record does not prove:

- that occupancy-boundary is the right demand policy
- that the demand set is a deadline or t-minus schedule
- that unnamed coarse tiles recover the fine scene
- that a matching receipt means the reconstruction is complete
