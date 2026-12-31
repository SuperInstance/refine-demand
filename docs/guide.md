# refine-demand guide

## Why demand is not the occupied set

The previous sitting named every occupied cell on tick 0 and refined those cells. Named and refined sets matched because demand was defined as the occupied set. That equality is bookkeeping. It does not select a boundary.

This crate names occupancy-boundary cells.

## Occupancy-boundary rule

A fine cell is demanded when either:

- it is occupied and at least one 4-neighbor is empty or missing, or
- it is empty and at least one 4-neighbor is occupied.

A missing cell is not named by this rule. A missing neighbor still counts as a boundary for an occupied cell.

## Edge rule

The grid is a torus. Cell `(0, y)` neighbors `(side-1, y)`. Cell `(x, 0)` neighbors `(x, side-1)`. This matches the spasim 2D torus used by the observe tape. Clamped edges are not used.

## Start coarse, refine named tiles

1. Build the factor-2 OR hull of the fine grid.
2. Build the occupancy-boundary demand set.
3. Refine only demanded fine tiles by writing the fine cell.
4. Leave every unnamed tile coarse.

`check_named_equals_refined` requires set equality of named tiles and refined tiles.

## Receipt

The receipt names:

- tick
- rule name `occupancy-boundary-4`
- edge rule `torus`
- cell indices, strictly increasing
- SHA-256 of the canonical demand bytes

Canonical bytes start with `refine-demand-v1\0`, then length-prefixed rule and edge strings, then little-endian tick, grid side, count, and indices.

## Observe tape test

Seed 0 tick 0 of the observe tape. The test reports the demand count and whether that set equals the occupied-cell set. A synthetic occupied block is included so the two sets differ even if a tape tick happens to match.

## What this crate does not do

Occupancy hull construction as a public product, t-minus scheduling, GPU refine, and proof. A demand-set equality is not a t-minus policy by itself.
