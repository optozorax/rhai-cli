# Optimization

Rhai is convenient first and fast second. For hot code, data shape and allocation patterns matter a lot.

## Measure First

Use the release binary when timing scripts.

```bash
./target-wsl/release/rhai-cli run script.rhai --max-duration 0
```

If the script prints a lot, redirect stdout so timings are easier to read:

```bash
./target-wsl/release/rhai-cli run script.rhai --max-duration 0 >/tmp/out.txt
```

## High-Value Rules

### Avoid passing large arrays/maps into user-defined functions in hot paths

User-defined functions take values, not Rust-style references. Passing a large array/object-map into a helper can clone it.

Good:

```rhai
let row_lo = adj_lo[b];
let row_hi = adj_hi[b];
if row_lo.get_bit(c) { ... }
```

Bad in a hot loop:

```rhai
fn is_adj(adj_lo, adj_hi, b, c) { ... }
```

If a helper is needed, prefer passing small scalars or small fixed-size arrays.

### Prefer fixed-shape arrays, blobs, or bitmasks over object maps

Object maps are string-keyed. Hot loops that build keys like `` `${a},${b},${c}` `` allocate a lot.

If the shape is known:

* use arrays for indexed data,
* use BLOBs for dense byte storage,
* use integer bitmasks for boolean adjacency/flags.

### Generate unique results directly instead of deduplicating later

A loop ordering that emits each item once is usually faster than:

* build candidate,
* sort small array,
* create string key,
* insert into map to dedupe.

For graph-like problems, canonical loop ordering often removes most temporary allocations.

### Avoid tiny transient arrays in hot loops

This pattern allocates repeatedly:

```rhai
let tri = [a, b, c];
tri.sort();
```

If values are already ordered by construction, encode them directly.

### Mutate nested arrays/blobs in place

These mutate the existing container and avoid extra copies:

```rhai
neighbors[i].push(j);
grid[x][y] = 1;
blob_row[k] = 255;
mask.set_bit(bit, true);
```

This is usually better than pulling a container out, rebuilding it, and assigning it back.

### Remove unnecessary sorting

If loop structure already produces increasing order, a later `.sort()` is wasted work.

## What Usually Matters Less Than Expected

### Printing is not always the main bottleneck

For large geometry scripts, the math and intermediate allocations can dominate. Removing final `print` calls may help only a little if the real cost is elsewhere.

### Recomputing a cheap value can be better than storing another large structure

Sometimes an extra `sqrt` is cheaper than allocating and filling another array for cached values.

## Practical Workflow

1. Get a correct version working.
2. Time it with the release binary.
3. Remove high-allocation patterns first:
   loops with string keys, `sort()` on tiny arrays, object-map churn.
4. Re-time after each structural change.
5. Only then micro-optimize arithmetic.
