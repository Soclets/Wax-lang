# Wax's benchmark results

Written by `wax-bench report` (see `bench/run.sh`). The benchmarks are D57's and D184's, run by D58's rules: every benchmark in every kind, every number saying its kind, and every answer checked before its time counts.

## Setup

- **Machine:** Apple M5, 10 cores, 24 GB.
- **System:** macOS 27.2.1 (27.2.0).
- **Wax:** this repository, built by `rustc 1.96.1 (31fca3adb 2026-06-26)`, release profile (optimised, link-time optimisation, one code unit).
- **Luau:** `0.736.0`, its interpreter, with native code generation off (the default of the `luau` command).
- **LuaJIT:** `LuaJIT 2.1.1787165859 -- Copyright (C) 2005-2026 Mike Pall. https://luajit.org/`, with `-joff` (its interpreter alone, a bar for goal 1 by D142) and without (its JIT on, for reference). It runs the Luau programs as they are, which are plain Lua.
- **Node:** `v24.16.0`, with `--jitless` (only Ignition, V8's bytecode interpreter) and without (V8's JITs on).
- **Java:** `openjdk version "26.0.2.1" 2026-08-18`, with `-Xint` (HotSpot's bytecode interpreter alone) and without (its JITs on, warmed up 30 times), for reference. Each program is compiled by `javac` first, outside its timing.
- **Python:** `Python 3.14.7`, with `gmpy2` `2.3.2` (on GMP), in `target/bench-python`, which `bench/run.sh` makes; Python's `decimal` is on libmpdec `4.0.1`.
- **How busy the machine was** (load averages over 1, 5 and 15 minutes): `{ 2.07 2.25 2.32 }` before, `{ 2.31 2.20 2.26 }` after. Other sessions were working on this machine during the run.
- **Runs:** each row is one process; `run` is called once (the first run), twice more to warm up, then 10 times, timed. The warmed-up Node and Java rows warm up 30 times instead; the from-cold Node row not at all.
- **Peak memory** is the whole process's, as the system reports it. **Load** is how long loading the script takes: inside the process for Wax (cold, then warm, when Wax reuses what it compiled for the same text), and as a whole process that starts, loads and stops for every engine.
- **Kinds:** Purpose isolates one thing; Normal is written plainly; Ceil is tuned. `Ceil.source` runs the tuned program on the usual build. `Ceil.machine` builds Wax's VM for this exact CPU, `Ceil.program` builds it with a profile of the benchmarks' own run, and `Ceil.machine.program` does both; a script is never compiled for a CPU (D46), so those apply to the VM. Luau, LuaJIT, Node and Java are the installed builds in every kind.

## D57's goals, judged Normal against Normal (D58)

| Goal | Benchmark | Wax | Against | Verdict |
|---|---|---|---|---|
| 1. Faster than Luau's interpreter | `fib(32)`, recursive | 31.28 ms | 73.10 ms | **met**: Wax takes 43% of its time |
| 1. Faster than Luau's interpreter | n-body, 100,000 steps | 53.50 ms | 69.73 ms | **met**: Wax takes 77% of its time |
| 1. Faster than Luau's interpreter | spectral-norm, size 200 | 17.59 ms | 26.98 ms | **met**: Wax takes 65% of its time |
| 1. Faster than Luau's interpreter | fannkuch-redux, 9 | 101.12 ms | 211.40 ms | **met**: Wax takes 48% of its time |
| 1. Faster than Luau's interpreter | word count, 500,000 words | 24.44 ms | 29.99 ms | **met**: Wax takes 82% of its time |
| 1. Faster than Luau's interpreter | text building, 20,000 joins | 340.13 µs | 161.43 ms | **met**: Wax takes 0.2% of its time |
| 1. Faster than Luau's interpreter | binary-trees, depth 14 | 103.24 ms | 130.11 ms | **met**: Wax takes 79% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.16 ms | 3.61 ms | **met**: Wax takes 60% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, resuming each | 20 ns | 34 ns | **met**: Wax takes 58% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from the same text | 161 ns | 183 ns | **met**: Wax takes 88% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from a text of its own | 4.51 µs | 4.77 µs | **met**: Wax takes 95% of its time |
| 1. Faster than LuaJIT's interpreter | `fib(32)`, recursive | 31.28 ms | 33.87 ms | **met**: Wax takes 92% of its time |
| 1. Faster than LuaJIT's interpreter | n-body, 100,000 steps | 53.50 ms | 71.74 ms | **met**: Wax takes 75% of its time |
| 1. Faster than LuaJIT's interpreter | spectral-norm, size 200 | 17.59 ms | 44.75 ms | **met**: Wax takes 39% of its time |
| 1. Faster than LuaJIT's interpreter | fannkuch-redux, 9 | 101.12 ms | 146.32 ms | **met**: Wax takes 69% of its time |
| 1. Faster than LuaJIT's interpreter | word count, 500,000 words | 24.44 ms | 31.10 ms | **met**: Wax takes 79% of its time |
| 1. Faster than LuaJIT's interpreter | text building, 20,000 joins | 340.13 µs | 42.18 ms | **met**: Wax takes 0.8% of its time |
| 1. Faster than LuaJIT's interpreter | binary-trees, depth 14 | 103.24 ms | 128.33 ms | **met**: Wax takes 80% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.16 ms | 2.90 ms | **met**: Wax takes 74% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, resuming each | 20 ns | 27 ns | **met**: Wax takes 74% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from the same text | 161 ns | 181 ns | **met**: Wax takes 89% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from a text of its own | 4.51 µs | 1.79 µs | for reference, no target (D150) |
| D171, D176. Within twice LuaJIT loading its own bytecode | patrolling scripts, loading each from a compiled file of its own | 545 ns | 284 ns | **met**: Wax takes 192% of its time |
| D176. Loading the same compiled file again | patrolling scripts, each loaded from one `.waxc` file, reusing what was verified | 139 ns | | for reference, no target |
| D171. Checking a `.waxc` file's signature, once per file | patrolling scripts, loading each signed file of its own, signature checked | 39.84 µs | | for reference, no target |
| D152. A door call through C as fast as a Rust door | 1,000,000 door calls from a loop | 11 ns | a Rust door: 8 ns; LuaJIT's C API: 7 ns | an aim, no target: 1.4× a Rust door's time |
| D155. Faster than Python's built-ins | `HugeInt`: 3000 factorial, 9,131 digits | 1.33 ms | 1.59 ms | **met**: Wax takes 84% of its time |
| D155. Faster than Python's built-ins | `HugeInt`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.42 ms | 1.55 ms | **met**: Wax takes 91% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 prices summed with tax, then split three ways | 119.48 ms | 166.08 ms | **met**: Wax takes 72% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 68.91 ms | 83.18 ms | **met**: Wax takes 83% of its time |
| D155. Faster than Python's built-ins | `HugeDecimal`: 2,000 years of exact 5% interest, 4,048 digits | 423.91 µs | 896.85 µs | **met**: Wax takes 47% of its time |
| D155. Faster than Python's built-ins | `HugeDecimal`: the money sums, kept exactly | 81.33 ms | 165.36 ms | **met**: Wax takes 49% of its time |
| 2. Faster than V8 `--jitless` | `fib(32)`, recursive | 31.28 ms | 96.58 ms | **met**: Wax takes 32% of its time |
| 2. Faster than V8 `--jitless` | n-body, 100,000 steps | 53.50 ms | 177.81 ms | **met**: Wax takes 30% of its time |
| 2. Within twice V8 `--jitless` | word count, 500,000 words | 24.44 ms | 51.84 ms | **met**: Wax takes 47% of its time |
| 2. Within twice V8 `--jitless` | text building, 20,000 joins | 340.13 µs | 523.60 µs | **met**: Wax takes 65% of its time |
| 6. Pausing costs about as much as a call | patrolling scripts | resume 20 ns | host call 37 ns | **met** |
| 5. Thousands of scripts, each costing kilobytes | patrolling scripts | 512 B each, counted | | **met** |

Goal 3, full V8 with its JITs, has no target, nor has LuaJIT with its JIT (D142): their rows are in every table for reference. Loading a script from a text of its own is judged against Luau's interpreter alone, with LuaJIT's shown beside it (D150). Goal 7 holds for every number here: every check was on, except in the table that measures what the checks cost.

## Java's interpreter, for reference, Normal against Normal

HotSpot's bytecode interpreter alone (`java -Xint`), each program compiled by `javac` before it runs, with Luau's interpreter beside it. No goal is set against Java; these are measured only.

| Benchmark | Wax | Java `-Xint` | Luau (interpreter) | Wax's share of Java's time |
|---|---|---|---|---|
| `fib(32)`, recursive | 31.28 ms | 91.33 ms | 73.10 ms | 34% |
| n-body, 100,000 steps | 53.50 ms | 63.29 ms | 69.73 ms | 85% |
| spectral-norm, size 200 | 17.59 ms | 27.03 ms | 26.98 ms | 65% |
| fannkuch-redux, 9 | 101.12 ms | 126.72 ms | 211.40 ms | 80% |
| word count, 500,000 words | 24.44 ms | 815.12 ms | 29.99 ms | 3.0% |
| text building, 20,000 joins | 340.13 µs | 115.10 ms | 161.43 ms | 0.3% |
| binary-trees, depth 14 | 103.24 ms | 158.09 ms | 130.11 ms | 65% |

## The big-number speed job of 2026-11-29: before and after

The fixed set (`bench/programs/bignum.*`), Purpose, means of 10 runs: before at cbcd118 (`bench/BIGNUM-BASELINE.md`),
after at 4d9db48, with Python and `gmpy2` from this run. Every answer was checked against Python's before its time
counted. The fixes are in PROGRESS.md, C43: powers of ten kept once worked out, a `Decimal`'s powers and division in
256-bit numbers, division by a power of ten through its reciprocal, no multiplying by one to line decimals up, text
written straight into the text being made, powers from the top bit down, and a quicker way for `+ - *`, `div` and
`rem`. The rows a percent or two slower are within what this busier machine's runs vary by.

| Type | Operation | Digits | Wax before | Wax after | Python | `gmpy2` | Before, share of Python | After, share of Python |
|---|---|---|---|---|---|---|---|---|
| `HugeInt` | adding | 18 | 130.14 ms | 85.84 ms | 46.38 ms | 59.39 ms | 275% | 185% |
| `HugeInt` | adding | 300 | 111.53 ms | 95.25 ms | 53.53 ms | 35.83 ms | 208% | 178% |
| `HugeInt` | adding | 3000 | 91.16 ms | 89.19 ms | 95.72 ms | 21.71 ms | 101% | 93% |
| `HugeInt` | multiplying | 18 | 124.47 ms | 89.92 ms | 84.04 ms | 77.62 ms | 148% | 107% |
| `HugeInt` | multiplying | 300 | 85.70 ms | 84.32 ms | 90.63 ms | 12.80 ms | 95% | 93% |
| `HugeInt` | multiplying | 3000 | 52.88 ms | 52.56 ms | 54.39 ms | 5.49 ms | 97% | 97% |
| `HugeInt` | dividing | 18 | 174.14 ms | 129.71 ms | 150.30 ms | 101.13 ms | 115% | 86% |
| `HugeInt` | dividing | 300 | 157.14 ms | 159.53 ms | 196.23 ms | 32.13 ms | 81% | 81% |
| `HugeInt` | dividing | 3000 | 126.94 ms | 128.15 ms | 130.43 ms | 12.38 ms | 98% | 98% |
| `HugeInt` | powers | 18 | 243.60 ms | 99.04 ms | 157.16 ms | 181.59 ms | 158% | 63% |
| `HugeInt` | powers | 300 | 52.55 ms | 49.12 ms | 39.16 ms | 13.34 ms | 132% | 125% |
| `HugeInt` | powers | 3000 | 29.13 ms | 20.95 ms | 16.70 ms | 2.28 ms | 172% | 125% |
| `HugeInt` | showing as text | 18 | 567.52 ms | 131.57 ms | 154.65 ms | 209.24 ms | 364% | 85% |
| `HugeInt` | showing as text | 300 | 219.14 ms | 138.57 ms | 114.53 ms | 69.30 ms | 191% | 121% |
| `HugeInt` | showing as text | 3000 | 95.26 ms | 79.54 ms | 124.10 ms | 15.48 ms | 77% | 64% |
| `Decimal` | adding | 6 | 60.98 ms | 63.47 ms | 61.22 ms | – | 93% | 104% |
| `Decimal` | adding | 34 | 62.38 ms | 64.06 ms | 66.71 ms | – | 92% | 96% |
| `Decimal` | multiplying | 6 | 30.28 ms | 31.02 ms | 35.64 ms | – | 85% | 87% |
| `Decimal` | multiplying | 34 | 84.25 ms | 76.13 ms | 48.82 ms | – | 163% | 156% |
| `Decimal` | dividing | 6 | 181.62 ms | 72.84 ms | 56.52 ms | – | 326% | 129% |
| `Decimal` | dividing | 34 | 289.19 ms | 89.64 ms | 115.07 ms | – | 246% | 78% |
| `Decimal` | powers | 6 | 137.75 ms | 79.72 ms | 100.44 ms | – | 133% | 79% |
| `Decimal` | powers | 34 | 1646.99 ms | 197.76 ms | 181.95 ms | – | 879% | 109% |
| `Decimal` | showing as text | 6 | 70.43 ms | 37.03 ms | 42.75 ms | – | 158% | 87% |
| `Decimal` | showing as text | 34 | 77.34 ms | 66.51 ms | 70.19 ms | – | 110% | 95% |
| `HugeDecimal` | adding | 18 | 179.47 ms | 105.48 ms | 118.73 ms | – | 150% | 89% |
| `HugeDecimal` | adding | 300 | 308.86 ms | 106.02 ms | 95.39 ms | – | 323% | 111% |
| `HugeDecimal` | adding | 3000 | 310.13 ms | 98.42 ms | 70.06 ms | – | 447% | 140% |
| `HugeDecimal` | multiplying | 18 | 110.13 ms | 89.66 ms | 123.87 ms | – | 91% | 72% |
| `HugeDecimal` | multiplying | 300 | 87.58 ms | 89.20 ms | 101.77 ms | – | 83% | 88% |
| `HugeDecimal` | multiplying | 3000 | 54.81 ms | 53.57 ms | 149.62 ms | – | 36% | 36% |
| `HugeDecimal` | dividing | 18 | 298.88 ms | 270.05 ms | 362.07 ms | – | 81% | 75% |
| `HugeDecimal` | dividing | 300 | 193.16 ms | 190.79 ms | 1100.51 ms | – | 17% | 17% |
| `HugeDecimal` | dividing | 3000 | 130.92 ms | 135.23 ms | 1161.53 ms | – | 11% | 12% |
| `HugeDecimal` | powers | 18 | 192.04 ms | 102.37 ms | 352.30 ms | – | 55% | 29% |
| `HugeDecimal` | powers | 300 | 53.71 ms | 60.32 ms | 75.35 ms | – | 73% | 80% |
| `HugeDecimal` | powers | 3000 | 33.84 ms | 23.89 ms | 52.35 ms | – | 64% | 46% |
| `HugeDecimal` | showing as text | 18 | 613.78 ms | 199.01 ms | 204.91 ms | – | 276% | 97% |
| `HugeDecimal` | showing as text | 300 | 230.49 ms | 135.74 ms | 38.77 ms | – | 550% | 350% |
| `HugeDecimal` | showing as text | 3000 | 96.38 ms | 80.11 ms | 4.04 ms | – | 2374% | 1981% |

## `fib(32)`, recursive

Tests: calls. Purpose isolates calls alone: a procedure calling itself 1,000 deep, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 86.93 ms | 816.37 µs | 86.00 ms | 104.65 ms | 3.0 MB | 369 B | 861.75 µs cold, 500 ns warm; 2.53 ms as a whole process | 32.0 KB counted by Wax; 176 B compiled |
| Luau (interpreter) | Purpose | 198.58 ms | 2.12 ms | 195.83 ms | 194.96 ms | 4.9 MB | 339 B | 5.24 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 89.33 ms | 1.14 ms | 87.86 ms | 88.76 ms | 1.9 MB | 339 B | 2.63 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 44.45 ms | 114.46 µs | 44.32 ms | 45.95 ms | 2.3 MB | 339 B | 2.49 ms as a whole process |  |
| Node `--jitless` | Purpose | 322.53 ms | 1.05 ms | 320.59 ms | 323.64 ms | 43.5 MB | 362 B | 18.82 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 121.49 ms | 460.42 µs | 120.99 ms | 121.62 ms | 49.3 MB | 362 B | 19.71 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 125.76 ms | 925.37 µs | 123.86 ms | 123.78 ms | 49.1 MB | 362 B | 19.23 ms as a whole process |  |
| Java `-Xint` | Purpose | 207.04 ms | 1.88 ms | 205.06 ms | 208.40 ms | 38.6 MB | 373 B | 17.07 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 42.89 ms | 269.68 µs | 42.52 ms | 44.40 ms | 42.0 MB | 373 B | 17.49 ms as a whole process |  |
| Wax | Normal | 31.28 ms | 251.95 µs | 30.82 ms | 30.53 ms | 3.0 MB | 161 B | 88.38 µs cold, 333 ns warm; 2.58 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled |
| Luau (interpreter) | Normal | 73.10 ms | 403.76 µs | 72.61 ms | 73.09 ms | 4.8 MB | 143 B | 5.10 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 33.87 ms | 177.16 µs | 33.48 ms | 33.85 ms | 1.9 MB | 143 B | 2.36 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 7.85 ms | 21.62 µs | 7.82 ms | 8.07 ms | 2.2 MB | 143 B | 2.27 ms as a whole process |  |
| Node `--jitless` | Normal | 96.58 ms | 1.22 ms | 94.03 ms | 95.27 ms | 43.5 MB | 137 B | 18.90 ms as a whole process |  |
| Node (JIT), from cold | Normal | 9.59 ms | 113.22 µs | 9.47 ms | 11.19 ms | 48.8 MB | 137 B | 18.51 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 9.59 ms | 79.14 µs | 9.47 ms | 10.24 ms | 48.7 MB | 137 B | 20.41 ms as a whole process |  |
| Java `-Xint` | Normal | 91.33 ms | 1.46 ms | 87.32 ms | 91.18 ms | 38.5 MB | 153 B | 17.05 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 2.93 ms | 60.27 µs | 2.88 ms | 3.22 ms | 41.9 MB | 153 B | 17.29 ms as a whole process |  |
| Wax | Ceil.source | 31.78 ms | 229.28 µs | 31.47 ms | 31.40 ms | 3.0 MB | 161 B | 89.29 µs cold, 292 ns warm; 2.52 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 30.21 ms | 363.06 µs | 29.64 ms | 50.06 ms | 3.0 MB | 161 B | 1.14 ms cold, 750 ns warm; 2.64 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.program | 29.90 ms | 80.61 µs | 29.80 ms | 51.73 ms | 2.6 MB | 161 B | 905.67 µs cold, 542 ns warm; 2.69 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 32.06 ms | 344.36 µs | 31.26 ms | 52.40 ms | 2.7 MB | 161 B | 862.92 µs cold, 375 ns warm; 2.54 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 70.38 ms | 180.31 µs | 70.18 ms | 71.04 ms | 4.9 MB | 143 B | 5.13 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 33.90 ms | 87.92 µs | 33.80 ms | 33.83 ms | 1.9 MB | 143 B | 2.46 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 7.49 ms | 25.93 µs | 7.44 ms | 7.66 ms | 2.2 MB | 143 B | 2.45 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 97.08 ms | 307.85 µs | 96.80 ms | 97.35 ms | 43.5 MB | 137 B | 18.84 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 9.50 ms | 205.00 µs | 9.38 ms | 11.46 ms | 48.7 MB | 137 B | 18.55 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 9.50 ms | 24.06 µs | 9.46 ms | 10.02 ms | 48.7 MB | 137 B | 18.70 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 91.06 ms | 459.08 µs | 90.16 ms | 90.11 ms | 38.4 MB | 153 B | 19.60 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 2.97 ms | 65.91 µs | 2.87 ms | 3.11 ms | 41.8 MB | 153 B | 20.15 ms as a whole process | the Normal program stands in |

## n-body, 100,000 steps

Tests: float maths, records. Purpose isolates float maths on one record's fields, 5,000,000 times, with nothing called or allocated.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 48.47 ms | 571.30 µs | 47.49 ms | 49.89 ms | 2.9 MB | 530 B | 136.29 µs cold, 292 ns warm; 2.66 ms as a whole process | 512 B counted by Wax; 232 B compiled |
| Luau (interpreter) | Purpose | 92.82 ms | 523.95 µs | 92.04 ms | 93.21 ms | 4.8 MB | 433 B | 5.70 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 77.62 ms | 348.12 µs | 77.15 ms | 77.33 ms | 1.9 MB | 433 B | 2.58 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 6.79 ms | 62.30 µs | 6.70 ms | 6.75 ms | 2.1 MB | 433 B | 2.49 ms as a whole process |  |
| Node `--jitless` | Purpose | 244.39 ms | 1.10 ms | 242.86 ms | 245.44 ms | 46.4 MB | 460 B | 19.24 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 18.64 ms | 187.00 µs | 18.41 ms | 19.17 ms | 50.5 MB | 460 B | 19.56 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 18.91 ms | 227.61 µs | 18.54 ms | 19.38 ms | 50.5 MB | 460 B | 18.64 ms as a whole process |  |
| Java `-Xint` | Purpose | 98.34 ms | 3.35 ms | 96.43 ms | 96.86 ms | 38.5 MB | 522 B | 16.83 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 6.06 ms | 89.02 µs | 5.89 ms | 15.97 ms | 42.0 MB | 522 B | 17.36 ms as a whole process |  |
| Wax | Normal | 53.50 ms | 680.91 µs | 52.40 ms | 54.91 ms | 3.5 MB | 3.4 KB | 294.08 µs cold, 333 ns warm; 2.84 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Luau (interpreter) | Normal | 69.73 ms | 289.06 µs | 69.47 ms | 69.80 ms | 4.8 MB | 3.0 KB | 5.23 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 71.74 ms | 471.54 µs | 71.14 ms | 71.55 ms | 1.9 MB | 3.0 KB | 2.52 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 5.21 ms | 26.86 µs | 5.17 ms | 5.37 ms | 2.2 MB | 3.0 KB | 2.47 ms as a whole process |  |
| Node `--jitless` | Normal | 177.81 ms | 4.04 ms | 173.28 ms | 179.94 ms | 48.4 MB | 3.1 KB | 18.72 ms as a whole process |  |
| Node (JIT), from cold | Normal | 3.87 ms | 9.05 µs | 3.86 ms | 5.68 ms | 52.1 MB | 3.1 KB | 19.51 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 3.88 ms | 25.76 µs | 3.84 ms | 5.75 ms | 52.1 MB | 3.1 KB | 18.90 ms as a whole process |  |
| Java `-Xint` | Normal | 63.29 ms | 820.82 µs | 62.37 ms | 63.55 ms | 38.5 MB | 3.4 KB | 16.98 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 3.50 ms | 55.98 µs | 3.44 ms | 9.14 ms | 43.6 MB | 3.4 KB | 17.81 ms as a whole process |  |
| Wax | Ceil.source | 47.31 ms | 245.02 µs | 47.00 ms | 48.80 ms | 3.4 MB | 3.4 KB | 262.71 µs cold, 375 ns warm; 2.93 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.machine | 48.39 ms | 328.68 µs | 47.80 ms | 48.95 ms | 3.5 MB | 3.4 KB | 321.21 µs cold, 375 ns warm; 2.88 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.program | 40.05 ms | 245.99 µs | 39.68 ms | 40.51 ms | 3.1 MB | 3.4 KB | 270.62 µs cold, 292 ns warm; 2.98 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.machine.program | 39.45 ms | 142.40 µs | 39.29 ms | 39.80 ms | 3.2 MB | 3.4 KB | 286.08 µs cold, 375 ns warm; 2.80 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Luau (interpreter) | Ceil.source | 70.44 ms | 696.55 µs | 69.43 ms | 70.20 ms | 4.8 MB | 3.0 KB | 5.92 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 72.94 ms | 379.50 µs | 72.54 ms | 72.58 ms | 1.9 MB | 3.0 KB | 2.73 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 5.27 ms | 34.29 µs | 5.22 ms | 5.39 ms | 2.2 MB | 3.0 KB | 2.65 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 178.39 ms | 3.96 ms | 173.61 ms | 182.69 ms | 48.3 MB | 3.1 KB | 18.88 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 3.90 ms | 28.87 µs | 3.85 ms | 5.64 ms | 52.1 MB | 3.1 KB | 18.92 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 3.87 ms | 13.68 µs | 3.85 ms | 5.68 ms | 52.0 MB | 3.1 KB | 18.78 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 61.02 ms | 180.62 µs | 60.79 ms | 65.33 ms | 38.5 MB | 3.4 KB | 16.96 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 3.50 ms | 94.75 µs | 3.42 ms | 7.72 ms | 43.7 MB | 3.4 KB | 17.69 ms as a whole process | the Normal program stands in |

## spectral-norm, size 200

Tests: loops, arrays, floats. Purpose isolates a loop over a list of 1,000 floats, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 13.75 ms | 86.77 µs | 13.57 ms | 13.79 ms | 3.1 MB | 391 B | 110.21 µs cold, 250 ns warm; 2.60 ms as a whole process | 8.5 KB counted by Wax; 216 B compiled |
| Luau (interpreter) | Purpose | 45.45 ms | 302.90 µs | 45.02 ms | 45.14 ms | 4.9 MB | 366 B | 5.09 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 76.97 ms | 72.22 µs | 76.84 ms | 77.07 ms | 2.0 MB | 366 B | 2.46 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 22.34 ms | 227.44 µs | 22.02 ms | 22.68 ms | 2.2 MB | 366 B | 2.41 ms as a whole process |  |
| Node `--jitless` | Purpose | 372.46 ms | 5.46 ms | 367.16 ms | 393.88 ms | 48.8 MB | 398 B | 19.09 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 34.54 ms | 36.26 ms | 15.65 ms | 21.17 ms | 53.0 MB | 398 B | 18.42 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 14.55 ms | 80.73 µs | 14.49 ms | 20.75 ms | 55.3 MB | 398 B | 18.79 ms as a whole process |  |
| Java `-Xint` | Purpose | 76.25 ms | 2.27 ms | 74.87 ms | 76.85 ms | 38.5 MB | 426 B | 16.90 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 9.54 ms | 144.41 µs | 9.37 ms | 12.31 ms | 42.3 MB | 426 B | 17.44 ms as a whole process |  |
| Wax | Normal | 17.59 ms | 96.43 µs | 17.44 ms | 18.15 ms | 3.3 MB | 1.2 KB | 159.58 µs cold, 292 ns warm; 2.61 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled |
| Luau (interpreter) | Normal | 26.98 ms | 552.56 µs | 26.38 ms | 27.14 ms | 4.8 MB | 981 B | 5.33 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 44.75 ms | 651.69 µs | 44.06 ms | 44.13 ms | 2.0 MB | 981 B | 2.43 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 1.53 ms | 11.13 µs | 1.52 ms | 1.70 ms | 2.3 MB | 981 B | 2.51 ms as a whole process |  |
| Node `--jitless` | Normal | 64.42 ms | 342.74 µs | 64.03 ms | 64.86 ms | 48.5 MB | 1.0 KB | 18.67 ms as a whole process |  |
| Node (JIT), from cold | Normal | 1.59 ms | 172.81 µs | 1.44 ms | 3.70 ms | 53.0 MB | 1.0 KB | 18.69 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 1.66 ms | 37.93 µs | 1.60 ms | 3.37 ms | 52.8 MB | 1.0 KB | 19.06 ms as a whole process |  |
| Java `-Xint` | Normal | 27.03 ms | 749.83 µs | 25.89 ms | 26.49 ms | 39.3 MB | 1.1 KB | 16.62 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 682.28 µs | 64.93 µs | 654.79 µs | 4.48 ms | 44.7 MB | 1.1 KB | 17.36 ms as a whole process |  |
| Wax | Ceil.source | 17.91 ms | 86.13 µs | 17.80 ms | 17.79 ms | 3.3 MB | 1.2 KB | 157.88 µs cold, 334 ns warm; 2.72 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 17.60 ms | 108.16 µs | 17.43 ms | 17.53 ms | 3.2 MB | 1.2 KB | 156.17 µs cold, 292 ns warm; 2.80 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.program | 17.84 ms | 45.47 µs | 17.79 ms | 17.72 ms | 3.0 MB | 1.2 KB | 145.25 µs cold, 125 ns warm; 2.70 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 17.61 ms | 172.62 µs | 17.42 ms | 17.60 ms | 3.0 MB | 1.2 KB | 133.00 µs cold, 209 ns warm; 2.64 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 27.24 ms | 249.04 µs | 26.77 ms | 27.09 ms | 4.8 MB | 981 B | 5.10 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 45.99 ms | 312.31 µs | 45.42 ms | 45.04 ms | 2.0 MB | 981 B | 2.49 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.53 ms | 17.61 µs | 1.51 ms | 1.71 ms | 2.3 MB | 981 B | 2.46 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 64.65 ms | 1.00 ms | 63.42 ms | 63.03 ms | 48.5 MB | 1.0 KB | 18.45 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 1.64 ms | 204.50 µs | 1.50 ms | 3.26 ms | 53.1 MB | 1.0 KB | 18.61 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 1.68 ms | 4.22 µs | 1.67 ms | 3.67 ms | 53.0 MB | 1.0 KB | 18.36 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 26.57 ms | 220.42 µs | 26.24 ms | 26.63 ms | 39.2 MB | 1.1 KB | 17.04 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 677.87 µs | 47.31 µs | 654.92 µs | 4.65 ms | 44.7 MB | 1.1 KB | 17.32 ms as a whole process | the Normal program stands in |

## fannkuch-redux, 9

Tests: array shuffling, `Int` maths. Purpose isolates reversing a list of 16 integers in place, 1,000,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 82.53 ms | 681.39 µs | 81.54 ms | 83.46 ms | 3.0 MB | 585 B | 110.00 µs cold, 292 ns warm; 2.64 ms as a whole process | 688 B counted by Wax; 280 B compiled |
| Luau (interpreter) | Purpose | 87.87 ms | 502.81 µs | 87.16 ms | 87.16 ms | 4.8 MB | 518 B | 5.14 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 53.29 ms | 453.48 µs | 52.73 ms | 51.49 ms | 1.9 MB | 518 B | 2.37 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 6.15 ms | 33.80 µs | 6.07 ms | 6.26 ms | 2.2 MB | 518 B | 2.35 ms as a whole process |  |
| Node `--jitless` | Purpose | 147.31 ms | 839.50 µs | 145.90 ms | 147.91 ms | 43.5 MB | 563 B | 18.87 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 3.66 ms | 36.96 µs | 3.62 ms | 4.51 ms | 49.4 MB | 563 B | 18.87 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 3.67 ms | 68.47 µs | 3.62 ms | 4.47 ms | 49.4 MB | 563 B | 18.82 ms as a whole process |  |
| Java `-Xint` | Purpose | 88.60 ms | 1.14 ms | 87.17 ms | 88.16 ms | 38.5 MB | 573 B | 16.78 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 3.38 ms | 300.78 µs | 2.53 ms | 5.90 ms | 42.1 MB | 573 B | 17.61 ms as a whole process |  |
| Wax | Normal | 101.12 ms | 104.45 µs | 100.93 ms | 100.83 ms | 3.2 MB | 1.8 KB | 166.42 µs cold, 458 ns warm; 2.69 ms as a whole process | 984 B counted by Wax; 664 B compiled |
| Luau (interpreter) | Normal | 211.40 ms | 1.63 ms | 207.33 ms | 212.02 ms | 4.8 MB | 1.7 KB | 5.20 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 146.32 ms | 403.09 µs | 145.63 ms | 144.45 ms | 2.0 MB | 1.7 KB | 2.51 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 48.36 ms | 386.78 µs | 47.79 ms | 49.40 ms | 2.3 MB | 1.7 KB | 2.40 ms as a whole process |  |
| Node `--jitless` | Normal | 155.23 ms | 214.98 µs | 154.93 ms | 156.64 ms | 45.7 MB | 1.7 KB | 18.59 ms as a whole process |  |
| Node (JIT), from cold | Normal | 14.04 ms | 50.73 µs | 13.94 ms | 15.58 ms | 52.0 MB | 1.7 KB | 18.58 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 14.54 ms | 174.36 µs | 14.28 ms | 15.78 ms | 52.3 MB | 1.7 KB | 19.26 ms as a whole process |  |
| Java `-Xint` | Normal | 126.72 ms | 398.42 µs | 126.17 ms | 128.70 ms | 51.2 MB | 1.7 KB | 16.70 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 12.82 ms | 198.47 µs | 12.52 ms | 21.37 ms | 82.0 MB | 1.7 KB | 17.42 ms as a whole process |  |
| Wax | Ceil.source | 100.27 ms | 443.76 µs | 99.74 ms | 101.52 ms | 3.2 MB | 1.8 KB | 161.04 µs cold, 292 ns warm; 2.60 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 99.59 ms | 628.85 µs | 99.09 ms | 99.46 ms | 3.2 MB | 1.8 KB | 153.38 µs cold, 250 ns warm; 2.71 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.program | 99.68 ms | 204.09 µs | 99.44 ms | 99.76 ms | 3.0 MB | 1.8 KB | 148.17 µs cold, 208 ns warm; 2.63 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 96.52 ms | 205.75 µs | 96.16 ms | 96.57 ms | 3.0 MB | 1.8 KB | 131.46 µs cold, 208 ns warm; 2.71 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 210.00 ms | 1.96 ms | 204.48 ms | 211.21 ms | 4.8 MB | 1.7 KB | 5.17 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 147.73 ms | 607.02 µs | 147.00 ms | 145.53 ms | 2.0 MB | 1.7 KB | 2.47 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 50.57 ms | 425.64 µs | 50.16 ms | 49.34 ms | 2.3 MB | 1.7 KB | 2.49 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 156.03 ms | 343.22 µs | 155.58 ms | 157.47 ms | 45.5 MB | 1.7 KB | 18.56 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 14.67 ms | 65.65 µs | 14.55 ms | 16.33 ms | 52.2 MB | 1.7 KB | 18.49 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 14.03 ms | 121.42 µs | 13.87 ms | 15.80 ms | 52.2 MB | 1.7 KB | 19.36 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 124.80 ms | 555.42 µs | 124.15 ms | 128.42 ms | 51.2 MB | 1.7 KB | 16.72 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 12.66 ms | 191.79 µs | 12.44 ms | 19.17 ms | 82.0 MB | 1.7 KB | 17.53 ms as a whole process | the Normal program stands in |

## word count, 500,000 words

Tests: `Dict` and `Text`. Purpose isolates looking up and counting 1,000 text keys in a `Dict`, 5,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 60.16 ms | 1.14 ms | 58.54 ms | 59.63 ms | 3.6 MB | 527 B | 110.58 µs cold, 416 ns warm; 2.51 ms as a whole process | 162.0 KB counted by Wax; 328 B compiled |
| Luau (interpreter) | Purpose | 63.21 ms | 129.76 µs | 63.07 ms | 62.99 ms | 4.8 MB | 540 B | 5.13 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 27.81 ms | 109.46 µs | 27.59 ms | 27.79 ms | 2.2 MB | 540 B | 2.41 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 4.60 ms | 20.34 µs | 4.56 ms | 4.64 ms | 2.4 MB | 540 B | 2.38 ms as a whole process |  |
| Node `--jitless` | Purpose | 242.48 ms | 1.48 ms | 240.09 ms | 244.66 ms | 48.7 MB | 514 B | 18.83 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 86.34 ms | 24.19 ms | 64.32 ms | 88.61 ms | 52.5 MB | 514 B | 18.63 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 67.26 ms | 2.07 ms | 64.83 ms | 90.56 ms | 52.7 MB | 514 B | 19.50 ms as a whole process |  |
| Java `-Xint` | Purpose | 1995.35 ms | 51.76 ms | 1929.42 ms | 2056.45 ms | 53.8 MB | 588 B | 17.44 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 35.62 ms | 514.11 µs | 34.88 ms | 63.47 ms | 156.8 MB | 588 B | 17.96 ms as a whole process |  |
| Wax | Normal | 24.44 ms | 108.19 µs | 24.26 ms | 24.55 ms | 4.2 MB | 532 B | 114.92 µs cold, 417 ns warm; 2.76 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled |
| Luau (interpreter) | Normal | 29.99 ms | 192.08 µs | 29.63 ms | 30.16 ms | 6.0 MB | 478 B | 5.13 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 31.10 ms | 795.23 µs | 29.17 ms | 30.43 ms | 3.1 MB | 478 B | 2.50 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 12.78 ms | 689.48 µs | 11.27 ms | 11.48 ms | 3.4 MB | 478 B | 2.50 ms as a whole process |  |
| Node `--jitless` | Normal | 51.84 ms | 405.62 µs | 51.06 ms | 53.05 ms | 56.8 MB | 477 B | 19.15 ms as a whole process |  |
| Node (JIT), from cold | Normal | 35.79 ms | 336.37 µs | 35.50 ms | 36.29 ms | 62.6 MB | 477 B | 19.33 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 35.95 ms | 458.31 µs | 35.21 ms | 35.87 ms | 87.9 MB | 477 B | 19.64 ms as a whole process |  |
| Java `-Xint` | Normal | 815.12 ms | 16.41 ms | 804.82 ms | 821.63 ms | 54.0 MB | 527 B | 17.82 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 14.71 ms | 171.81 µs | 14.50 ms | 32.73 ms | 159.2 MB | 527 B | 17.67 ms as a whole process |  |
| Wax | Ceil.source | 24.70 ms | 106.99 µs | 24.61 ms | 24.73 ms | 4.2 MB | 532 B | 121.75 µs cold, 333 ns warm; 2.72 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 24.81 ms | 135.62 µs | 24.62 ms | 24.75 ms | 4.3 MB | 532 B | 114.08 µs cold, 375 ns warm; 2.67 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.program | 22.64 ms | 137.31 µs | 22.41 ms | 22.87 ms | 4.1 MB | 532 B | 102.08 µs cold, 209 ns warm; 2.68 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 21.46 ms | 68.74 µs | 21.38 ms | 21.88 ms | 4.1 MB | 532 B | 88.79 µs cold, 209 ns warm; 2.59 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 30.44 ms | 255.42 µs | 30.03 ms | 30.38 ms | 6.0 MB | 478 B | 5.23 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 31.71 ms | 345.34 µs | 31.09 ms | 31.86 ms | 3.1 MB | 478 B | 2.55 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 12.16 ms | 484.75 µs | 11.39 ms | 13.34 ms | 3.4 MB | 478 B | 2.56 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 58.71 ms | 13.20 ms | 53.14 ms | 54.42 ms | 56.6 MB | 477 B | 20.33 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 35.62 ms | 372.70 µs | 35.13 ms | 36.73 ms | 62.6 MB | 477 B | 20.85 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 35.76 ms | 251.46 µs | 35.34 ms | 36.65 ms | 88.3 MB | 477 B | 19.26 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 812.75 ms | 2.80 ms | 809.88 ms | 817.83 ms | 54.1 MB | 527 B | 17.04 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 14.78 ms | 222.16 µs | 14.44 ms | 32.26 ms | 159.5 MB | 527 B | 17.58 ms as a whole process | the Normal program stands in |

## text building, 20,000 joins

Tests: joining text many times. Purpose isolates one text growing by two characters, 30,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 299.20 µs | 6.15 µs | 294.17 µs | 323.50 µs | 3.3 MB | 213 B | 74.08 µs cold, 417 ns warm; 2.62 ms as a whole process | 64.6 KB counted by Wax; 96 B compiled |
| Luau (interpreter) | Purpose | 144.15 ms | 368.50 µs | 143.47 ms | 145.75 ms | 10.2 MB | 195 B | 5.19 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 32.08 ms | 179.80 µs | 31.84 ms | 31.30 ms | 3.6 MB | 195 B | 2.50 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 20.90 ms | 167.02 µs | 20.67 ms | 21.12 ms | 3.8 MB | 195 B | 2.47 ms as a whole process |  |
| Node `--jitless` | Purpose | 376.48 µs | 147.02 µs | 243.08 µs | 1.04 ms | 52.5 MB | 223 B | 18.92 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 216.22 µs | 148.34 µs | 85.54 µs | 920.92 µs | 57.9 MB | 223 B | 19.07 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 174.25 µs | 168.59 µs | 59.46 µs | 902.00 µs | 58.5 MB | 223 B | 19.14 ms as a whole process |  |
| Java `-Xint` | Purpose | 102.30 ms | 519.70 µs | 101.37 ms | 125.19 ms | 398.9 MB | 234 B | 17.12 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 26.50 ms | 305.21 µs | 26.09 ms | 54.15 ms | 1 GB | 234 B | 17.62 ms as a whole process |  |
| Wax | Normal | 340.13 µs | 5.12 µs | 333.96 µs | 361.21 µs | 3.5 MB | 180 B | 88.71 µs cold, 500 ns warm; 2.66 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled |
| Luau (interpreter) | Normal | 161.43 ms | 647.63 µs | 160.29 ms | 163.46 ms | 12.2 MB | 138 B | 5.16 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 42.18 ms | 529.56 µs | 41.27 ms | 41.30 ms | 5.2 MB | 138 B | 2.45 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 19.64 ms | 143.62 µs | 19.31 ms | 20.22 ms | 5.2 MB | 138 B | 2.54 ms as a whole process |  |
| Node `--jitless` | Normal | 523.60 µs | 361.04 µs | 285.62 µs | 1.25 ms | 61.7 MB | 155 B | 18.51 ms as a whole process |  |
| Node (JIT), from cold | Normal | 502.13 µs | 478.28 µs | 121.75 µs | 1.43 ms | 65.2 MB | 155 B | 18.68 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 281.09 µs | 319.33 µs | 133.12 µs | 1.10 ms | 69.3 MB | 155 B | 18.68 ms as a whole process |  |
| Java `-Xint` | Normal | 115.10 ms | 549.94 µs | 114.28 ms | 141.84 ms | 399.0 MB | 169 B | 16.69 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 32.49 ms | 230.72 µs | 32.19 ms | 60.95 ms | 1 GB | 169 B | 18.42 ms as a whole process |  |
| Wax | Ceil.source | 341.32 µs | 7.77 µs | 330.88 µs | 362.67 µs | 3.5 MB | 180 B | 87.88 µs cold, 334 ns warm; 2.67 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 352.57 µs | 12.55 µs | 339.62 µs | 378.50 µs | 3.5 MB | 180 B | 88.38 µs cold, 458 ns warm; 2.71 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.program | 290.27 µs | 5.74 µs | 283.00 µs | 312.50 µs | 3.2 MB | 180 B | 65.04 µs cold, 292 ns warm; 2.47 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 282.63 µs | 3.54 µs | 279.62 µs | 307.62 µs | 3.2 MB | 180 B | 64.71 µs cold, 250 ns warm; 2.51 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 162.16 ms | 549.77 µs | 161.54 ms | 165.06 ms | 12.5 MB | 138 B | 5.13 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 43.56 ms | 444.98 µs | 43.02 ms | 45.48 ms | 5.3 MB | 138 B | 2.52 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 20.41 ms | 357.50 µs | 19.79 ms | 20.44 ms | 5.2 MB | 138 B | 2.52 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 556.23 µs | 351.60 µs | 313.17 µs | 1.26 ms | 61.6 MB | 155 B | 19.63 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 499.24 µs | 476.21 µs | 126.42 µs | 1.04 ms | 65.4 MB | 155 B | 19.43 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 296.37 µs | 334.10 µs | 134.29 µs | 1.07 ms | 69.4 MB | 155 B | 19.63 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 11.21 ms | 175.18 µs | 11.04 ms | 11.31 ms | 42.6 MB | 322 B | 19.32 ms as a whole process |  |
| Java (JIT), warmed up | Ceil.source | 116.10 µs | 82.87 µs | 80.71 µs | 1.48 ms | 53.8 MB | 322 B | 18.11 ms as a whole process |  |

## binary-trees, depth 14

Tests: making and dropping heap values (joined by D72). Purpose isolates making and dropping a tree 10 deep, 2,000 times, never reading it.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 79.33 ms | 825.54 µs | 77.95 ms | 80.57 ms | 3.2 MB | 513 B | 110.96 µs cold, 291 ns warm; 2.71 ms as a whole process | 65.9 KB counted by Wax; 216 B compiled |
| Luau (interpreter) | Purpose | 95.72 ms | 808.30 µs | 94.78 ms | 95.63 ms | 4.8 MB | 411 B | 5.03 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 119.04 ms | 1.52 ms | 116.43 ms | 119.90 ms | 2.6 MB | 411 B | 2.73 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 96.29 ms | 455.53 µs | 95.56 ms | 96.54 ms | 2.9 MB | 411 B | 2.81 ms as a whole process |  |
| Node `--jitless` | Purpose | 77.69 ms | 1.06 ms | 76.28 ms | 81.16 ms | 59.7 MB | 444 B | 20.45 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 10.68 ms | 412.38 µs | 10.19 ms | 13.12 ms | 65.9 MB | 444 B | 19.90 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 10.63 ms | 677.49 µs | 10.10 ms | 13.72 ms | 115.0 MB | 444 B | 19.46 ms as a whole process |  |
| Java `-Xint` | Purpose | 149.11 ms | 943.81 µs | 147.64 ms | 152.48 ms | 70.0 MB | 595 B | 16.97 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 10.16 ms | 189.26 µs | 9.99 ms | 15.58 ms | 401.7 MB | 595 B | 17.71 ms as a whole process |  |
| Wax | Normal | 103.24 ms | 617.83 µs | 102.46 ms | 103.60 ms | 7.8 MB | 948 B | 140.46 µs cold, 250 ns warm; 2.85 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled |
| Luau (interpreter) | Normal | 130.11 ms | 585.91 µs | 128.96 ms | 128.57 ms | 40.4 MB | 799 B | 5.25 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 128.33 ms | 1.04 ms | 127.05 ms | 126.81 ms | 41.2 MB | 799 B | 2.50 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 81.72 ms | 1.28 ms | 79.36 ms | 81.98 ms | 44.1 MB | 799 B | 2.41 ms as a whole process |  |
| Node `--jitless` | Normal | 113.70 ms | 2.00 ms | 112.32 ms | 114.90 ms | 213.6 MB | 878 B | 18.78 ms as a whole process |  |
| Node (JIT), from cold | Normal | 14.98 ms | 1.14 ms | 13.49 ms | 17.63 ms | 129.8 MB | 878 B | 19.18 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 13.71 ms | 236.96 µs | 13.42 ms | 17.03 ms | 224.1 MB | 878 B | 20.35 ms as a whole process |  |
| Java `-Xint` | Normal | 158.09 ms | 1.02 ms | 156.92 ms | 164.73 ms | 86.9 MB | 1.0 KB | 16.80 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 9.83 ms | 252.12 µs | 9.61 ms | 17.61 ms | 518.2 MB | 1.0 KB | 17.48 ms as a whole process |  |
| Wax | Ceil.source | 102.74 ms | 1.02 ms | 101.40 ms | 103.94 ms | 7.8 MB | 948 B | 134.25 µs cold, 292 ns warm; 2.71 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 98.96 ms | 888.67 µs | 97.06 ms | 100.87 ms | 7.8 MB | 948 B | 133.38 µs cold, 375 ns warm; 2.67 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.program | 96.69 ms | 491.68 µs | 95.82 ms | 96.73 ms | 7.5 MB | 948 B | 112.38 µs cold, 208 ns warm; 2.72 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 94.47 ms | 1.02 ms | 93.21 ms | 96.23 ms | 7.5 MB | 948 B | 111.58 µs cold, 83 ns warm; 2.73 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 131.76 ms | 6.46 ms | 128.06 ms | 130.18 ms | 44.1 MB | 799 B | 5.77 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 129.94 ms | 1.29 ms | 128.03 ms | 132.46 ms | 39.9 MB | 799 B | 2.63 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 82.69 ms | 1.15 ms | 81.63 ms | 82.85 ms | 43.8 MB | 799 B | 2.39 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 115.22 ms | 2.32 ms | 111.74 ms | 119.33 ms | 213.4 MB | 878 B | 20.44 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 15.24 ms | 1.11 ms | 14.14 ms | 18.34 ms | 129.3 MB | 878 B | 20.16 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 13.68 ms | 61.35 µs | 13.61 ms | 17.31 ms | 224.3 MB | 878 B | 19.50 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 160.48 ms | 1.12 ms | 158.05 ms | 163.87 ms | 86.8 MB | 1.0 KB | 17.09 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 9.73 ms | 250.06 µs | 9.53 ms | 17.21 ms | 518.1 MB | 1.0 KB | 17.56 ms as a whole process | the Normal program stands in |

## The pandemic simulator (D184), Normal, with no goal

Tests: records, `match`, lists of lists, a door, random numbers and small float maths, together, as a game's scripts mix them. A town of 10,000 people, made from a seed, lives through 200 days of each of three germs. Each day people move on a 100 by 100 grid, the infected may pass the germ to people in their own and the eight cells around, at odds from its catchiness and the other person's immune system; the sick recover or get worse by their health, and may die by its deadliness, their health and their age; and immunity fades. The random numbers are the script's own, the same generator in both languages (Park and Miller's), so every engine plays the same epidemics. The answer is each day's count of healthy, infected, recovered and dead, all 600 days checked. D184 sets no goal: Luau's interpreter is the yardstick, and the rows are shown for reference. The Luau program runs on LuaJIT as it is; there's no JavaScript or Java version.

The germs, handed over by the host, through a door for Wax and by the driver for Luau:

| Germ | Catchiness | Days before symptoms | Deadliness | Days immunity lasts |
|---|---|---|---|---|
| flu | 0.3 | 2 | 0.002 | 365 |
| plague | 0.6 | 1 | 0.3 | 400 |
| cold | 0.25 | 1 | 0.0 | 30 |

How each epidemic plays out, from the checked answer:

| Germ | Most infected at once | Infected on days 50, 100, 150, 200 | Healthy, recovered and dead on day 200 |
|---|---|---|---|
| flu | 1,848 on day 26 | 523, 0, 0, 0 | 784, 9,189, 27 |
| plague | 1,553 on day 20 | 109, 1, 0, 0 | 560, 5,902, 3,538 |
| cold | 1,182 on day 75 | 653, 697, 796, 696 | 4,188, 5,116, 0 |

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Normal | 1085.87 ms | 19.28 ms | 1066.15 ms | 1050.12 ms | 7.1 MB | 5.8 KB | 361.25 µs cold, 416 ns warm; 2.97 ms as a whole process | 2.3 MB counted by Wax; 3.2 KB compiled |
| Luau (interpreter) | Normal | 1292.84 ms | 27.81 ms | 1270.66 ms | 1287.32 ms | 22.6 MB | 5.0 KB | 5.42 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 1472.79 ms | 17.39 ms | 1448.66 ms | 1428.43 ms | 14.3 MB | 5.0 KB | 2.51 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 550.54 ms | 17.29 ms | 536.22 ms | 576.84 ms | 19.8 MB | 5.0 KB | 2.59 ms as a whole process |  |

Wax takes 84% of Luau's interpreter's time here, for reference: D184 sets no goal.

## 1,000 patrolling scripts

Tests: loading, pausing, footprint. Each script is loaded from its own copy of the same text and paused in its patrol; then every one is resumed 100 times, and then a procedure of each is called 100 times. Purpose isolates pausing: one script, resumed 1000000 times. Each row is 10 whole processes. Loading is timed three ways: every script from a text of its own, so that nothing compiled is reused; every script from the same text, where Wax reuses what it compiled, and the other engines compile once and make each script from that; and every script from a compiled file of its own, a `.waxc` for Wax and `string.dump`'s bytecode, as `luajit -b` writes it, for LuaJIT (D171). Wax frees each script loaded from a text or a file of its own inside its timing, before loading the next.

| Engine | Kind | Load, each from its own text | Load, each from the same text | Load, each from a compiled file (D141) | Resume, each | Call, each | Memory, each script | Peak memory | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 63.72 µs (±22.42 µs, least 51.79 µs) | 19.56 µs (±3.61 µs, least 14.79 µs) | 10.95 µs (±9.18 µs, least 7.00 µs) | 19 ns (±0 ns, least 18 ns) | 38 ns (±0 ns, least 37 ns) | 512 B | 4.5 MB | counted by Wax |
| Luau (interpreter) | Purpose | 10.42 µs (±388 ns, least 9.88 µs) | 18.26 µs (±3.26 µs, least 15.71 µs) | ? | 41 ns (±1 ns, least 39 ns) | 20 ns (±1 ns, least 18 ns) | 3.0 KB | 4.9 MB | the engine's own heap |
| LuaJIT `-joff` | Purpose | 3.70 µs (±483 ns, least 3.00 µs) | 7.00 µs (±1.70 µs, least 4.00 µs) | 1.70 µs (±1.25 µs, least 1.00 µs) | 21 ns (±1 ns, least 20 ns) | 14 ns (±1 ns, least 13 ns) | 1.2 KB | 1.9 MB | the engine's own heap |
| LuaJIT (JIT) | Purpose | 3.60 µs (±699 ns, least 3.00 µs) | 6.80 µs (±1.48 µs, least 4.00 µs) | 1.00 µs (±471 ns, least 0 ns) | 13 ns (±0 ns, least 13 ns) | 0 ns (±0 ns, least 0 ns) | 1.2 KB | 2.2 MB | the engine's own heap |
| Node `--jitless` | Purpose | 29.20 µs (±8.46 µs, least 19.04 µs) | 42.62 µs (±9.90 µs, least 36.96 µs) | ? | 57 ns (±1 ns, least 56 ns) | 30 ns (±1 ns, least 29 ns) | 0 B | 45.9 MB | the engine's own heap |
| Node (JIT) | Purpose | 34.04 µs (±5.44 µs, least 18.88 µs) | 38.29 µs (±1.56 µs, least 35.75 µs) | ? | 9 ns (±1 ns, least 8 ns) | 2 ns (±0 ns, least 2 ns) | 0 B | 53.2 MB | the engine's own heap |
| Wax | Normal | 4.51 µs (±24 ns, least 4.48 µs) | 161 ns (±8 ns, least 144 ns) | 545 ns (±10 ns, least 527 ns) | 20 ns (±0 ns, least 20 ns) | 37 ns (±0 ns, least 37 ns) | 512 B | 10.5 MB | counted by Wax |
| Luau (interpreter) | Normal | 4.77 µs (±134 ns, least 4.62 µs) | 183 ns (±8 ns, least 167 ns) | ? | 34 ns (±1 ns, least 33 ns) | 18 ns (±1 ns, least 17 ns) | 2.0 KB | 6.3 MB | the engine's own heap |
| LuaJIT `-joff` | Normal | 1.79 µs (±15 ns, least 1.77 µs) | 181 ns (±7 ns, least 171 ns) | 284 ns (±9 ns, least 275 ns) | 27 ns (±1 ns, least 26 ns) | 16 ns (±3 ns, least 13 ns) | 1.0 KB | 5.2 MB | the engine's own heap |
| LuaJIT (JIT) | Normal | 1.82 µs (±24 ns, least 1.79 µs) | 409 ns (±66 ns, least 337 ns) | 501 ns (±43 ns, least 393 ns) | 95 ns (±1 ns, least 92 ns) | 104 ns (±5 ns, least 100 ns) | 1.0 KB | 6.1 MB | the engine's own heap |
| Node `--jitless` | Normal | 1.16 µs (±14 ns, least 1.14 µs) | 673 ns (±23 ns, least 640 ns) | ? | 51 ns (±1 ns, least 50 ns) | 24 ns (±1 ns, least 23 ns) | 643 B | 48.9 MB | the engine's own heap |
| Node (JIT) | Normal | 1.11 µs (±28 ns, least 1.08 µs) | 671 ns (±23 ns, least 634 ns) | ? | 22 ns (±0 ns, least 21 ns) | 6 ns (±1 ns, least 5 ns) | 643 B | 56.1 MB | the engine's own heap |
| Wax | Ceil.source | 4.60 µs (±60 ns, least 4.51 µs) | 162 ns (±12 ns, least 144 ns) | 547 ns (±18 ns, least 526 ns) | 20 ns (±0 ns, least 20 ns) | 38 ns (±0 ns, least 37 ns) | 512 B | 10.5 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.machine | 4.55 µs (±37 ns, least 4.49 µs) | 157 ns (±12 ns, least 141 ns) | 549 ns (±17 ns, least 534 ns) | 21 ns (±1 ns, least 20 ns) | 38 ns (±1 ns, least 37 ns) | 512 B | 10.4 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.program | 3.90 µs (±45 ns, least 3.85 µs) | 142 ns (±5 ns, least 132 ns) | 468 ns (±20 ns, least 449 ns) | 17 ns (±0 ns, least 17 ns) | 34 ns (±0 ns, least 33 ns) | 512 B | 10.2 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.machine.program | 3.85 µs (±17 ns, least 3.83 µs) | 150 ns (±5 ns, least 142 ns) | 469 ns (±16 ns, least 456 ns) | 17 ns (±0 ns, least 17 ns) | 34 ns (±0 ns, least 34 ns) | 512 B | 10.2 MB | counted by Wax; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 4.98 µs (±203 ns, least 4.60 µs) | 188 ns (±6 ns, least 178 ns) | ? | 34 ns (±1 ns, least 33 ns) | 18 ns (±1 ns, least 17 ns) | 2.0 KB | 6.3 MB | the engine's own heap; the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 1.80 µs (±19 ns, least 1.78 µs) | 181 ns (±7 ns, least 172 ns) | 288 ns (±13 ns, least 272 ns) | 27 ns (±1 ns, least 26 ns) | 15 ns (±2 ns, least 13 ns) | 1.0 KB | 5.2 MB | the engine's own heap; the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.83 µs (±25 ns, least 1.78 µs) | 352 ns (±18 ns, least 335 ns) | 492 ns (±85 ns, least 252 ns) | 92 ns (±2 ns, least 90 ns) | 105 ns (±11 ns, least 100 ns) | 1.0 KB | 6.0 MB | the engine's own heap; the Normal program stands in |
| Node `--jitless` | Ceil.source | 1.16 µs (±13 ns, least 1.14 µs) | 678 ns (±17 ns, least 655 ns) | ? | 51 ns (±1 ns, least 49 ns) | 24 ns (±0 ns, least 23 ns) | 643 B | 48.8 MB | the engine's own heap; the Normal program stands in |
| Node (JIT) | Ceil.source | 1.11 µs (±34 ns, least 1.05 µs) | 668 ns (±15 ns, least 642 ns) | ? | 22 ns (±1 ns, least 21 ns) | 6 ns (±1 ns, least 5 ns) | 643 B | 56.0 MB | the engine's own heap; the Normal program stands in |

## What Wax's checks cost (Purpose)

D58 asks for the cost of Wax's checks to be measured, not guessed. Each row runs a Normal program on a build of the VM with one kind of check left out. Those builds exist only for this table: a script never runs without its checks (D17).

| Benchmark | With every check | Without the-float-check |
|---|---|---|
| `fib(32)`, recursive | 31.72 ms | 31.87 ms (+0.5%) |
| n-body, 100,000 steps | 53.48 ms | 48.27 ms (-9.7%) |
| spectral-norm, size 200 | 17.76 ms | 17.26 ms (-2.8%) |
| fannkuch-redux, 9 | 100.35 ms | 100.41 ms (+0.1%) |
| word count, 500,000 words | 24.68 ms | 24.89 ms (+0.9%) |
| text building, 20,000 joins | 337.18 µs | 340.83 µs (+1.1%) |
| binary-trees, depth 14 | 102.41 ms | 102.69 ms (+0.3%) |

## The big number types, one operation at a time (Purpose)

The fixed set of the big-number speed job: each type's operations on numbers of each size, over and over, with the same programs in Wax (`bench/programs/bignum.TYPE.wax`), in Python (`bignum.TYPE.py`, with `int`, or `decimal` set to decimal128's rules for `Decimal` and with room for every digit for `HugeDecimal`) and, for `HugeInt`, in `gmpy2` for reference. Sizes are in digits; a `Decimal` holds 34 at most. Python is the bar; `gmpy2` has no target.

| Type | Operation | Digits | Wax mean | Wax least | Python mean | Python least | `gmpy2` mean | Wax's share of Python's time |
|---|---|---|---|---|---|---|---|---|
| `HugeInt` | adding | 18 | 85.84 ms | 85.26 ms | 46.38 ms | 45.82 ms | 59.39 ms | 185% |
| `HugeInt` | adding | 300 | 95.25 ms | 94.40 ms | 53.53 ms | 53.27 ms | 35.83 ms | 178% |
| `HugeInt` | adding | 3000 | 89.19 ms | 88.76 ms | 95.72 ms | 92.30 ms | 21.71 ms | 93% |
| `HugeInt` | multiplying | 18 | 89.92 ms | 89.54 ms | 84.04 ms | 83.74 ms | 77.62 ms | 107% |
| `HugeInt` | multiplying | 300 | 84.32 ms | 84.06 ms | 90.63 ms | 90.44 ms | 12.80 ms | 93% |
| `HugeInt` | multiplying | 3000 | 52.56 ms | 52.46 ms | 54.39 ms | 54.09 ms | 5.49 ms | 97% |
| `HugeInt` | dividing | 18 | 129.71 ms | 127.55 ms | 150.30 ms | 149.63 ms | 101.13 ms | 86% |
| `HugeInt` | dividing | 300 | 159.53 ms | 159.40 ms | 196.23 ms | 195.11 ms | 32.13 ms | 81% |
| `HugeInt` | dividing | 3000 | 128.15 ms | 127.91 ms | 130.43 ms | 130.28 ms | 12.38 ms | 98% |
| `HugeInt` | powers | 18 | 99.04 ms | 98.67 ms | 157.16 ms | 154.78 ms | 181.59 ms | 63% |
| `HugeInt` | powers | 300 | 49.12 ms | 48.83 ms | 39.16 ms | 38.94 ms | 13.34 ms | 125% |
| `HugeInt` | powers | 3000 | 20.95 ms | 20.80 ms | 16.70 ms | 16.63 ms | 2.28 ms | 125% |
| `HugeInt` | showing as text | 18 | 131.57 ms | 130.67 ms | 154.65 ms | 153.54 ms | 209.24 ms | 85% |
| `HugeInt` | showing as text | 300 | 138.57 ms | 138.40 ms | 114.53 ms | 114.30 ms | 69.30 ms | 121% |
| `HugeInt` | showing as text | 3000 | 79.54 ms | 79.41 ms | 124.10 ms | 123.65 ms | 15.48 ms | 64% |
| `Decimal` | adding | 6 | 63.47 ms | 63.09 ms | 61.22 ms | 59.94 ms | – | 104% |
| `Decimal` | adding | 34 | 64.06 ms | 63.77 ms | 66.71 ms | 65.75 ms | – | 96% |
| `Decimal` | multiplying | 6 | 31.02 ms | 30.97 ms | 35.64 ms | 35.42 ms | – | 87% |
| `Decimal` | multiplying | 34 | 76.13 ms | 75.85 ms | 48.82 ms | 48.50 ms | – | 156% |
| `Decimal` | dividing | 6 | 72.84 ms | 72.69 ms | 56.52 ms | 56.05 ms | – | 129% |
| `Decimal` | dividing | 34 | 89.64 ms | 86.89 ms | 115.07 ms | 113.70 ms | – | 78% |
| `Decimal` | powers | 6 | 79.72 ms | 79.28 ms | 100.44 ms | 100.29 ms | – | 79% |
| `Decimal` | powers | 34 | 197.76 ms | 193.38 ms | 181.95 ms | 181.41 ms | – | 109% |
| `Decimal` | showing as text | 6 | 37.03 ms | 36.82 ms | 42.75 ms | 40.94 ms | – | 87% |
| `Decimal` | showing as text | 34 | 66.51 ms | 65.88 ms | 70.19 ms | 69.99 ms | – | 95% |
| `HugeDecimal` | adding | 18 | 105.48 ms | 105.08 ms | 118.73 ms | 117.64 ms | – | 89% |
| `HugeDecimal` | adding | 300 | 106.02 ms | 105.56 ms | 95.39 ms | 94.58 ms | – | 111% |
| `HugeDecimal` | adding | 3000 | 98.42 ms | 91.05 ms | 70.06 ms | 69.36 ms | – | 140% |
| `HugeDecimal` | multiplying | 18 | 89.66 ms | 89.13 ms | 123.87 ms | 122.36 ms | – | 72% |
| `HugeDecimal` | multiplying | 300 | 89.20 ms | 87.00 ms | 101.77 ms | 99.75 ms | – | 88% |
| `HugeDecimal` | multiplying | 3000 | 53.57 ms | 53.19 ms | 149.62 ms | 148.50 ms | – | 36% |
| `HugeDecimal` | dividing | 18 | 270.05 ms | 268.75 ms | 362.07 ms | 349.06 ms | – | 75% |
| `HugeDecimal` | dividing | 300 | 190.79 ms | 188.85 ms | 1100.51 ms | 1075.60 ms | – | 17% |
| `HugeDecimal` | dividing | 3000 | 135.23 ms | 131.06 ms | 1161.53 ms | 1150.93 ms | – | 12% |
| `HugeDecimal` | powers | 18 | 102.37 ms | 101.67 ms | 352.30 ms | 349.36 ms | – | 29% |
| `HugeDecimal` | powers | 300 | 60.32 ms | 55.47 ms | 75.35 ms | 74.41 ms | – | 80% |
| `HugeDecimal` | powers | 3000 | 23.89 ms | 23.79 ms | 52.35 ms | 51.74 ms | – | 46% |
| `HugeDecimal` | showing as text | 18 | 199.01 ms | 197.05 ms | 204.91 ms | 204.16 ms | – | 97% |
| `HugeDecimal` | showing as text | 300 | 135.74 ms | 133.96 ms | 38.77 ms | 38.55 ms | – | 350% |
| `HugeDecimal` | showing as text | 3000 | 80.11 ms | 79.57 ms | 4.04 ms | 3.96 ms | – | 1981% |

## The big number types against Python (D155, D159), Normal

Python's built-ins are the bar: `int` for `HugeInt`, and `decimal` for `Decimal` (set to decimal128's rules) and `HugeDecimal` (with room for every digit, so it's exact). `gmpy2`, Python's binding to GMP, is shown for reference, with no target; it has no decimal type, so it runs the `HugeInt` programs only. The `Float` row shows what exactness costs.

| Program | Wax mean | Wax deviation | Wax least | Wax peak memory | Python mean | Python least | `gmpy2` mean |
|---|---|---|---|---|---|---|---|
| `HugeInt`: 3000 factorial, 9,131 digits | 1.33 ms | 12.77 µs | 1.31 ms | 3.7 MB | 1.59 ms | 1.55 ms | 315.11 µs |
| `HugeInt`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.42 ms | 13.78 µs | 1.38 ms | 3.5 MB | 1.55 ms | 1.52 ms | 1.10 ms |
| `Decimal`: 1,000,000 prices summed with tax, then split three ways | 119.48 ms | 659.82 µs | 118.64 ms | 3.1 MB | 166.08 ms | 164.94 ms | – |
| `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 68.91 ms | 581.52 µs | 68.25 ms | 3.1 MB | 83.18 ms | 82.33 ms | – |
| `HugeDecimal`: 2,000 years of exact 5% interest, 4,048 digits | 423.91 µs | 11.46 µs | 407.42 µs | 3.5 MB | 896.85 µs | 852.00 µs | – |
| `HugeDecimal`: the money sums, kept exactly | 81.33 ms | 1.87 ms | 77.73 ms | 3.2 MB | 165.36 ms | 164.60 ms | – |
| the money sums in `Float`s, as a yardstick | 10.48 ms | 230.24 µs | 9.99 ms | 3.0 MB | – | – | – |

## Door calls through C (D136, D152), Purpose

A loop calling a host door 1,000,000 times, each call handing it two integers it multiplies and adds to a total; the time is the best of seven runs, divided by the calls. Wax's door is written in C, through Wax's C API (`crates/wax-c/tests/api_test.c`), and in Rust, which the C API aims to match. `LuaJIT`'s is a C function registered with its C API, reading its numbers with `luaL_checkinteger`, as Wax's door checks their kinds (`bench/drivers/doors.luajit.c`). Luau's C library isn't installed here, so it has no row.

| Engine | Door written in | Each call | Notes |
|---|---|---|---|
| Wax | C | 11 ns | |
| Wax | Rust | 8 ns | |
| LuaJIT `-joff` | C | 7 ns | |
| LuaJIT (JIT) | C | 7 ns | |
