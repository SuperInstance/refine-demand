# refine-demand

[Source](https://github.com/SuperInstance/refine-demand) · [API docs](https://docs.rs/refine-demand) · [crates.io](https://crates.io/crates/refine-demand)

`refine-demand` starts from a coarse occupancy view, builds a demand set, and refines only demanded tiles. Unnamed tiles stay coarse. Every refined tile is named, and every named tile is refined.

The demand rule on this crate is occupancy-boundary cells, not the occupied-cell set. A fine cell is demanded when it is occupied and at least one 4-neighbor is empty or missing, or when it is empty and at least one 4-neighbor is occupied. Missing neighbors count as boundary. Edges wrap on a torus.

The demand set is receipted: tick, rule name, cell indices, and a SHA-256 of the canonical demand bytes. A demand-set equality is not a t-minus policy by itself.

Library name: `refine_demand`.

## Install

```sh
cargo add refine-demand
```

To run the tests from a clone:

```sh
cargo test
```

## Level 1 — demand on a small grid

```rust
use refine_demand::{occupancy_boundary_demand, Cell, Grid};

let mut grid = Grid::filled(4, Cell::Empty).unwrap();
grid.set(1, 1, Cell::Occupied).unwrap();
let demand = occupancy_boundary_demand(&grid).unwrap();
assert!(demand.contains(&5));
assert_ne!(demand, grid.occupied_indices());
```

## Level 2 — refine only named tiles

`refine_from_boundary` builds the factor-2 OR hull, names occupancy-boundary cells, and writes fine values only on those tiles. `check_named_equals_refined` fails if a named tile stayed coarse or an unnamed tile was refined.

## Level 3 — receipt

Canonical demand bytes name the rule, the torus edge rule, the tick, the grid side, and the strictly increasing cell indices. The receipt digest is SHA-256 of those bytes.

## Level 4 — what equality does not prove

Matching named tiles to refined tiles shows that this demand set was applied. It does not show that occupancy-boundary is the right policy, that the demand set is a t-minus schedule, or that a coarse tile is a proof of the fine scene.

Read [docs/guide.md](docs/guide.md) for the rules and [docs/agents.md](docs/agents.md) for the call contract.

## Related crates

- [`occupancy-tile`](https://crates.io/crates/occupancy-tile): builds the coarse view this starts from
- [`tile-splat`](https://crates.io/crates/tile-splat): puts the cells into a GPU tile shape

## License

MIT OR Apache-2.0.
