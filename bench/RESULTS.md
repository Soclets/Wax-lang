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
- **How busy the machine was** (load averages over 1, 5 and 15 minutes): `{ 2.53 2.49 2.33 }` before, `{ 1.84 2.12 2.22 }` after. Other sessions were working on this machine during the run.
- **Runs:** each row is one process; `run` is called once (the first run), twice more to warm up, then 10 times, timed. The warmed-up Node and Java rows warm up 30 times instead; the from-cold Node row not at all.
- **Peak memory** is the whole process's, as the system reports it. **Load** is how long loading the script takes: inside the process for Wax (cold, then warm, when Wax reuses what it compiled for the same text), and as a whole process that starts, loads and stops for every engine.
- **Kinds:** Purpose isolates one thing; Normal is written plainly; Ceil is tuned. `Ceil.source` runs the tuned program on the usual build. `Ceil.machine` builds Wax's VM for this exact CPU, `Ceil.program` builds it with a profile of the benchmarks' own run, and `Ceil.machine.program` does both; a script is never compiled for a CPU (D46), so those apply to the VM. Luau, LuaJIT, Node and Java are the installed builds in every kind.

## D57's goals, judged Normal against Normal (D58)

| Goal | Benchmark | Wax | Against | Verdict |
|---|---|---|---|---|
| 1. Faster than Luau's interpreter | `fib(32)`, recursive | 33.50 ms | 73.24 ms | **met**: Wax takes 46% of its time |
| 1. Faster than Luau's interpreter | n-body, 100,000 steps | 52.49 ms | 70.01 ms | **met**: Wax takes 75% of its time |
| 1. Faster than Luau's interpreter | spectral-norm, size 200 | 18.07 ms | 27.64 ms | **met**: Wax takes 65% of its time |
| 1. Faster than Luau's interpreter | fannkuch-redux, 9 | 99.26 ms | 216.57 ms | **met**: Wax takes 46% of its time |
| 1. Faster than Luau's interpreter | word count, 500,000 words | 24.78 ms | 30.30 ms | **met**: Wax takes 82% of its time |
| 1. Faster than Luau's interpreter | text building, 20,000 joins | 338.28 µs | 165.49 ms | **met**: Wax takes 0.2% of its time |
| 1. Faster than Luau's interpreter | binary-trees, depth 14 | 101.91 ms | 135.97 ms | **met**: Wax takes 75% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.25 ms | 3.70 ms | **met**: Wax takes 61% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, resuming each | 21 ns | 35 ns | **met**: Wax takes 59% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from the same text | 182 ns | 198 ns | **met**: Wax takes 92% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from a text of its own | 4.67 µs | 4.87 µs | **met**: Wax takes 96% of its time |
| 1. Faster than LuaJIT's interpreter | `fib(32)`, recursive | 33.50 ms | 33.86 ms | **met**: Wax takes 99% of its time |
| 1. Faster than LuaJIT's interpreter | n-body, 100,000 steps | 52.49 ms | 72.10 ms | **met**: Wax takes 73% of its time |
| 1. Faster than LuaJIT's interpreter | spectral-norm, size 200 | 18.07 ms | 46.22 ms | **met**: Wax takes 39% of its time |
| 1. Faster than LuaJIT's interpreter | fannkuch-redux, 9 | 99.26 ms | 148.47 ms | **met**: Wax takes 67% of its time |
| 1. Faster than LuaJIT's interpreter | word count, 500,000 words | 24.78 ms | 30.63 ms | **met**: Wax takes 81% of its time |
| 1. Faster than LuaJIT's interpreter | text building, 20,000 joins | 338.28 µs | 41.51 ms | **met**: Wax takes 0.8% of its time |
| 1. Faster than LuaJIT's interpreter | binary-trees, depth 14 | 101.91 ms | 128.81 ms | **met**: Wax takes 79% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.25 ms | 3.04 ms | **met**: Wax takes 74% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, resuming each | 21 ns | 28 ns | **met**: Wax takes 73% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from the same text | 182 ns | 188 ns | **met**: Wax takes 97% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from a text of its own | 4.67 µs | 1.81 µs | for reference, no target (D150) |
| D171, D176. Within twice LuaJIT loading its own bytecode | patrolling scripts, loading each from a compiled file of its own | 544 ns | 296 ns | **met**: Wax takes 184% of its time |
| D176. Loading the same compiled file again | patrolling scripts, each loaded from one `.waxc` file, reusing what was verified | 141 ns | | for reference, no target |
| D171. Checking a `.waxc` file's signature, once per file | patrolling scripts, loading each signed file of its own, signature checked | 40.69 µs | | for reference, no target |
| D152. A door call through C as fast as a Rust door | 1,000,000 door calls from a loop | 11 ns | a Rust door: 8 ns; LuaJIT's C API: 7 ns | an aim, no target: 1.4× a Rust door's time |
| D155. Faster than Python's built-ins | `HugeInt`: 3000 factorial, 9,131 digits | 1.34 ms | 1.60 ms | **met**: Wax takes 83% of its time |
| D155. Faster than Python's built-ins | `HugeInt`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.43 ms | 1.53 ms | **met**: Wax takes 93% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 prices summed with tax, then split three ways | 119.08 ms | 164.62 ms | **met**: Wax takes 72% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 68.72 ms | 82.46 ms | **met**: Wax takes 83% of its time |
| D155. Faster than Python's built-ins | `HugeDecimal`: 2,000 years of exact 5% interest, 4,048 digits | 423.10 µs | 905.70 µs | **met**: Wax takes 47% of its time |
| D155. Faster than Python's built-ins | `HugeDecimal`: the money sums, kept exactly | 81.78 ms | 167.86 ms | **met**: Wax takes 49% of its time |
| 2. Faster than V8 `--jitless` | `fib(32)`, recursive | 33.50 ms | 95.40 ms | **met**: Wax takes 35% of its time |
| 2. Faster than V8 `--jitless` | n-body, 100,000 steps | 52.49 ms | 177.25 ms | **met**: Wax takes 30% of its time |
| 2. Within twice V8 `--jitless` | word count, 500,000 words | 24.78 ms | 50.68 ms | **met**: Wax takes 49% of its time |
| 2. Within twice V8 `--jitless` | text building, 20,000 joins | 338.28 µs | 511.90 µs | **met**: Wax takes 66% of its time |
| 6. Pausing costs about as much as a call | patrolling scripts | resume 21 ns | host call 38 ns | **met** |
| 5. Thousands of scripts, each costing kilobytes | patrolling scripts | 512 B each, counted | | **met** |

Goal 3, full V8 with its JITs, has no target, nor has LuaJIT with its JIT (D142): their rows are in every table for reference. Loading a script from a text of its own is judged against Luau's interpreter alone, with LuaJIT's shown beside it (D150). Goal 7 holds for every number here: every check was on, except in the table that measures what the checks cost.

## Java's interpreter, for reference, Normal against Normal

HotSpot's bytecode interpreter alone (`java -Xint`), each program compiled by `javac` before it runs, with Luau's interpreter beside it. No goal is set against Java; these are measured only.

| Benchmark | Wax | Java `-Xint` | Luau (interpreter) | Wax's share of Java's time |
|---|---|---|---|---|
| `fib(32)`, recursive | 33.50 ms | 90.78 ms | 73.24 ms | 37% |
| n-body, 100,000 steps | 52.49 ms | 61.24 ms | 70.01 ms | 86% |
| spectral-norm, size 200 | 18.07 ms | 27.09 ms | 27.64 ms | 67% |
| fannkuch-redux, 9 | 99.26 ms | 120.74 ms | 216.57 ms | 82% |
| word count, 500,000 words | 24.78 ms | 807.41 ms | 30.30 ms | 3.1% |
| text building, 20,000 joins | 338.28 µs | 114.13 ms | 165.49 ms | 0.3% |
| binary-trees, depth 14 | 101.91 ms | 174.65 ms | 135.97 ms | 58% |

## The big-number speed job of 2026-11-29: before and after

The fixed set (`bench/programs/bignum.*`), Purpose, means of 10 runs: before at cbcd118 (`bench/BIGNUM-BASELINE.md`),
after at 4e9ba80, with Python and `gmpy2` from this run. Every answer was checked against Python's before its time
counted. The fixes are in PROGRESS.md, C43: powers of ten kept once worked out, a `Decimal`'s powers and division in
256-bit numbers, division by a power of ten through its reciprocal, no multiplying by one to line decimals up, text
written straight into the text being made, powers from the top bit down, and a quicker way for `+ - *`, `div` and
`rem`. `Decimal` adding and multiplying at 6 digits are 2 to 4% slower than before, which alternating runs of the two
builds confirm, most likely from the one check every number operation now passes first; `HugeDecimal` dividing at 18
digits varies from 270 to 360 ms between runs of the same build.

| Type | Operation | Digits | Wax before | Wax after | Python | `gmpy2` | Before, share of Python | After, share of Python |
|---|---|---|---|---|---|---|---|---|
| `HugeInt` | adding | 18 | 130.14 ms | 88.02 ms | 47.05 ms | 59.80 ms | 275% | 187% |
| `HugeInt` | adding | 300 | 111.53 ms | 94.77 ms | 54.38 ms | 37.61 ms | 208% | 174% |
| `HugeInt` | adding | 3000 | 91.16 ms | 89.49 ms | 92.89 ms | 20.83 ms | 101% | 96% |
| `HugeInt` | multiplying | 18 | 124.47 ms | 89.30 ms | 84.89 ms | 77.66 ms | 148% | 105% |
| `HugeInt` | multiplying | 300 | 85.70 ms | 83.54 ms | 90.91 ms | 13.64 ms | 95% | 92% |
| `HugeInt` | multiplying | 3000 | 52.88 ms | 53.10 ms | 55.82 ms | 5.47 ms | 97% | 95% |
| `HugeInt` | dividing | 18 | 174.14 ms | 137.79 ms | 153.95 ms | 100.25 ms | 115% | 90% |
| `HugeInt` | dividing | 300 | 157.14 ms | 158.14 ms | 196.86 ms | 32.24 ms | 81% | 80% |
| `HugeInt` | dividing | 3000 | 126.94 ms | 128.35 ms | 130.75 ms | 12.47 ms | 98% | 98% |
| `HugeInt` | powers | 18 | 243.60 ms | 99.61 ms | 156.63 ms | 178.15 ms | 158% | 64% |
| `HugeInt` | powers | 300 | 52.55 ms | 39.43 ms | 39.11 ms | 13.47 ms | 132% | 101% |
| `HugeInt` | powers | 3000 | 29.13 ms | 20.73 ms | 16.75 ms | 2.28 ms | 172% | 124% |
| `HugeInt` | showing as text | 18 | 567.52 ms | 131.42 ms | 155.41 ms | 211.09 ms | 364% | 85% |
| `HugeInt` | showing as text | 300 | 219.14 ms | 140.42 ms | 115.54 ms | 69.66 ms | 191% | 122% |
| `HugeInt` | showing as text | 3000 | 95.26 ms | 80.17 ms | 126.78 ms | 15.42 ms | 77% | 63% |
| `Decimal` | adding | 6 | 60.98 ms | 62.80 ms | 66.56 ms | – | 93% | 94% |
| `Decimal` | adding | 34 | 62.38 ms | 64.87 ms | 67.01 ms | – | 92% | 97% |
| `Decimal` | multiplying | 6 | 30.28 ms | 31.66 ms | 35.84 ms | – | 85% | 88% |
| `Decimal` | multiplying | 34 | 84.25 ms | 77.59 ms | 50.22 ms | – | 163% | 154% |
| `Decimal` | dividing | 6 | 181.62 ms | 80.17 ms | 61.65 ms | – | 326% | 130% |
| `Decimal` | dividing | 34 | 289.19 ms | 93.66 ms | 114.92 ms | – | 246% | 82% |
| `Decimal` | powers | 6 | 137.75 ms | 84.01 ms | 103.97 ms | – | 133% | 81% |
| `Decimal` | powers | 34 | 1646.99 ms | 196.43 ms | 183.81 ms | – | 879% | 107% |
| `Decimal` | showing as text | 6 | 70.43 ms | 37.62 ms | 47.45 ms | – | 158% | 79% |
| `Decimal` | showing as text | 34 | 77.34 ms | 68.61 ms | 70.70 ms | – | 110% | 97% |
| `HugeDecimal` | adding | 18 | 179.47 ms | 105.00 ms | 115.09 ms | – | 150% | 91% |
| `HugeDecimal` | adding | 300 | 308.86 ms | 106.45 ms | 95.68 ms | – | 323% | 111% |
| `HugeDecimal` | adding | 3000 | 310.13 ms | 91.18 ms | 69.39 ms | – | 447% | 131% |
| `HugeDecimal` | multiplying | 18 | 110.13 ms | 90.47 ms | 131.88 ms | – | 91% | 69% |
| `HugeDecimal` | multiplying | 300 | 87.58 ms | 86.38 ms | 100.04 ms | – | 83% | 86% |
| `HugeDecimal` | multiplying | 3000 | 54.81 ms | 52.73 ms | 148.23 ms | – | 36% | 36% |
| `HugeDecimal` | dividing | 18 | 298.88 ms | 325.46 ms | 375.11 ms | – | 81% | 87% |
| `HugeDecimal` | dividing | 300 | 193.16 ms | 190.33 ms | 1116.01 ms | – | 17% | 17% |
| `HugeDecimal` | dividing | 3000 | 130.92 ms | 131.69 ms | 1168.28 ms | – | 11% | 11% |
| `HugeDecimal` | powers | 18 | 192.04 ms | 102.83 ms | 350.49 ms | – | 55% | 29% |
| `HugeDecimal` | powers | 300 | 53.71 ms | 48.54 ms | 73.70 ms | – | 73% | 66% |
| `HugeDecimal` | powers | 3000 | 33.84 ms | 23.85 ms | 51.77 ms | – | 64% | 46% |
| `HugeDecimal` | showing as text | 18 | 613.78 ms | 198.38 ms | 204.56 ms | – | 276% | 97% |
| `HugeDecimal` | showing as text | 300 | 230.49 ms | 137.15 ms | 38.39 ms | – | 550% | 357% |
| `HugeDecimal` | showing as text | 3000 | 96.38 ms | 79.90 ms | 4.05 ms | – | 2374% | 1971% |

## `fib(32)`, recursive

Tests: calls. Purpose isolates calls alone: a procedure calling itself 1,000 deep, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 87.90 ms | 1.12 ms | 86.68 ms | 90.53 ms | 3.0 MB | 369 B | 490.17 µs cold, 292 ns warm; 2.58 ms as a whole process | 32.0 KB counted by Wax; 176 B compiled |
| Luau (interpreter) | Purpose | 202.61 ms | 7.64 ms | 197.21 ms | 197.25 ms | 4.8 MB | 339 B | 5.41 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 97.80 ms | 9.20 ms | 89.62 ms | 89.16 ms | 1.9 MB | 339 B | 2.62 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 46.29 ms | 1.35 ms | 44.82 ms | 46.43 ms | 2.3 MB | 339 B | 2.58 ms as a whole process |  |
| Node `--jitless` | Purpose | 329.10 ms | 10.28 ms | 322.20 ms | 327.98 ms | 43.5 MB | 362 B | 19.02 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 127.17 ms | 1.02 ms | 126.23 ms | 130.22 ms | 49.5 MB | 362 B | 19.31 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 126.49 ms | 395.64 µs | 125.91 ms | 126.33 ms | 49.4 MB | 362 B | 19.78 ms as a whole process |  |
| Java `-Xint` | Purpose | 208.23 ms | 2.55 ms | 203.68 ms | 209.39 ms | 38.6 MB | 373 B | 17.20 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 44.37 ms | 450.98 µs | 43.90 ms | 46.24 ms | 42.1 MB | 373 B | 17.87 ms as a whole process |  |
| Wax | Normal | 33.50 ms | 317.98 µs | 32.91 ms | 33.93 ms | 3.0 MB | 161 B | 89.92 µs cold, 375 ns warm; 2.76 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled |
| Luau (interpreter) | Normal | 73.24 ms | 1.05 ms | 72.01 ms | 72.89 ms | 4.8 MB | 143 B | 5.22 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 33.86 ms | 218.72 µs | 33.65 ms | 34.10 ms | 1.9 MB | 143 B | 2.46 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 7.10 ms | 26.66 µs | 7.05 ms | 7.33 ms | 2.2 MB | 143 B | 2.48 ms as a whole process |  |
| Node `--jitless` | Normal | 95.40 ms | 790.28 µs | 93.96 ms | 94.17 ms | 43.5 MB | 137 B | 19.12 ms as a whole process |  |
| Node (JIT), from cold | Normal | 10.13 ms | 418.81 µs | 9.65 ms | 11.42 ms | 48.7 MB | 137 B | 19.63 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 10.36 ms | 169.16 µs | 9.94 ms | 11.15 ms | 48.7 MB | 137 B | 19.74 ms as a whole process |  |
| Java `-Xint` | Normal | 90.78 ms | 768.86 µs | 89.24 ms | 88.85 ms | 38.5 MB | 153 B | 17.27 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 2.97 ms | 62.20 µs | 2.89 ms | 3.37 ms | 41.8 MB | 153 B | 17.59 ms as a whole process |  |
| Wax | Ceil.source | 33.97 ms | 322.37 µs | 33.31 ms | 33.46 ms | 3.0 MB | 161 B | 88.38 µs cold, 292 ns warm; 2.69 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 31.33 ms | 410.59 µs | 30.69 ms | 51.45 ms | 3.0 MB | 161 B | 1.22 ms cold, 1.00 µs warm; 2.66 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.program | 29.92 ms | 324.76 µs | 29.41 ms | 50.58 ms | 2.6 MB | 161 B | 890.46 µs cold, 417 ns warm; 2.77 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 32.77 ms | 412.80 µs | 31.74 ms | 54.50 ms | 2.6 MB | 161 B | 908.46 µs cold, 458 ns warm; 2.66 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 71.68 ms | 223.14 µs | 71.33 ms | 71.84 ms | 4.9 MB | 143 B | 5.23 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 33.90 ms | 98.37 µs | 33.69 ms | 33.72 ms | 1.9 MB | 143 B | 2.41 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 7.97 ms | 20.94 µs | 7.93 ms | 8.18 ms | 2.2 MB | 143 B | 2.57 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 94.88 ms | 1.63 ms | 92.75 ms | 95.43 ms | 43.6 MB | 137 B | 18.39 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 9.45 ms | 30.41 µs | 9.41 ms | 10.73 ms | 48.7 MB | 137 B | 18.63 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 9.52 ms | 31.87 µs | 9.49 ms | 11.09 ms | 48.8 MB | 137 B | 19.31 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 90.79 ms | 478.77 µs | 90.12 ms | 91.65 ms | 38.5 MB | 153 B | 17.06 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 2.95 ms | 66.32 µs | 2.91 ms | 3.26 ms | 41.9 MB | 153 B | 17.63 ms as a whole process | the Normal program stands in |

## n-body, 100,000 steps

Tests: float maths, records. Purpose isolates float maths on one record's fields, 5,000,000 times, with nothing called or allocated.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 47.35 ms | 311.21 µs | 46.84 ms | 48.92 ms | 2.9 MB | 530 B | 130.54 µs cold, 334 ns warm; 2.49 ms as a whole process | 512 B counted by Wax; 232 B compiled |
| Luau (interpreter) | Purpose | 92.42 ms | 473.27 µs | 91.86 ms | 91.65 ms | 4.8 MB | 433 B | 5.35 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 77.14 ms | 288.97 µs | 76.70 ms | 76.45 ms | 1.9 MB | 433 B | 2.48 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 6.80 ms | 35.07 µs | 6.77 ms | 6.87 ms | 2.1 MB | 433 B | 2.56 ms as a whole process |  |
| Node `--jitless` | Purpose | 250.39 ms | 15.21 ms | 244.10 ms | 245.82 ms | 46.5 MB | 460 B | 19.51 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 19.10 ms | 162.11 µs | 18.94 ms | 19.28 ms | 50.4 MB | 460 B | 19.22 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 18.89 ms | 160.20 µs | 18.60 ms | 19.15 ms | 50.3 MB | 460 B | 18.72 ms as a whole process |  |
| Java `-Xint` | Purpose | 98.01 ms | 1.08 ms | 96.97 ms | 97.52 ms | 38.4 MB | 522 B | 17.28 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 6.08 ms | 110.97 µs | 5.95 ms | 17.59 ms | 41.9 MB | 522 B | 17.53 ms as a whole process |  |
| Wax | Normal | 52.49 ms | 390.64 µs | 51.87 ms | 53.39 ms | 3.5 MB | 3.4 KB | 308.54 µs cold, 375 ns warm; 3.07 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Luau (interpreter) | Normal | 70.01 ms | 208.03 µs | 69.62 ms | 70.48 ms | 4.8 MB | 3.0 KB | 5.27 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 72.10 ms | 467.06 µs | 71.38 ms | 71.45 ms | 1.9 MB | 3.0 KB | 2.47 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 5.21 ms | 25.62 µs | 5.17 ms | 5.39 ms | 2.2 MB | 3.0 KB | 2.35 ms as a whole process |  |
| Node `--jitless` | Normal | 177.25 ms | 3.99 ms | 171.95 ms | 183.87 ms | 48.3 MB | 3.1 KB | 19.01 ms as a whole process |  |
| Node (JIT), from cold | Normal | 3.88 ms | 16.51 µs | 3.86 ms | 5.76 ms | 52.0 MB | 3.1 KB | 19.50 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 3.90 ms | 37.89 µs | 3.86 ms | 5.69 ms | 52.2 MB | 3.1 KB | 18.90 ms as a whole process |  |
| Java `-Xint` | Normal | 61.24 ms | 382.07 µs | 60.86 ms | 64.53 ms | 38.4 MB | 3.4 KB | 17.17 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 3.52 ms | 82.26 µs | 3.45 ms | 5.47 ms | 43.6 MB | 3.4 KB | 17.82 ms as a whole process |  |
| Wax | Ceil.source | 47.06 ms | 769.02 µs | 46.34 ms | 49.19 ms | 3.5 MB | 3.4 KB | 307.50 µs cold, 250 ns warm; 2.79 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.machine | 47.06 ms | 406.75 µs | 46.46 ms | 49.89 ms | 3.5 MB | 3.4 KB | 293.42 µs cold, 333 ns warm; 3.01 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.program | 40.03 ms | 217.35 µs | 39.82 ms | 40.21 ms | 3.1 MB | 3.4 KB | 272.58 µs cold, 250 ns warm; 2.95 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.machine.program | 39.71 ms | 183.00 µs | 39.46 ms | 40.16 ms | 3.1 MB | 3.4 KB | 287.12 µs cold, 250 ns warm; 2.82 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Luau (interpreter) | Ceil.source | 70.24 ms | 203.36 µs | 69.97 ms | 70.14 ms | 4.8 MB | 3.0 KB | 5.22 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 71.75 ms | 327.76 µs | 71.22 ms | 72.44 ms | 1.9 MB | 3.0 KB | 2.65 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 5.28 ms | 44.86 µs | 5.22 ms | 5.48 ms | 2.2 MB | 3.0 KB | 2.49 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 178.57 ms | 3.94 ms | 173.38 ms | 180.29 ms | 48.2 MB | 3.1 KB | 18.74 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 3.89 ms | 20.53 µs | 3.87 ms | 5.90 ms | 52.0 MB | 3.1 KB | 19.09 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 3.88 ms | 29.22 µs | 3.83 ms | 5.64 ms | 52.0 MB | 3.1 KB | 19.04 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 60.93 ms | 215.99 µs | 60.59 ms | 64.20 ms | 38.5 MB | 3.4 KB | 17.08 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 3.51 ms | 52.83 µs | 3.44 ms | 7.61 ms | 43.6 MB | 3.4 KB | 17.70 ms as a whole process | the Normal program stands in |

## spectral-norm, size 200

Tests: loops, arrays, floats. Purpose isolates a loop over a list of 1,000 floats, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 14.01 ms | 83.82 µs | 13.83 ms | 13.94 ms | 3.1 MB | 391 B | 117.29 µs cold, 250 ns warm; 2.76 ms as a whole process | 8.5 KB counted by Wax; 216 B compiled |
| Luau (interpreter) | Purpose | 45.71 ms | 329.14 µs | 45.20 ms | 45.30 ms | 4.8 MB | 366 B | 5.24 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 77.41 ms | 193.15 µs | 77.06 ms | 77.19 ms | 2.0 MB | 366 B | 2.53 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 23.22 ms | 139.86 µs | 22.99 ms | 23.50 ms | 2.2 MB | 366 B | 2.61 ms as a whole process |  |
| Node `--jitless` | Purpose | 382.01 ms | 6.12 ms | 375.01 ms | 386.72 ms | 48.8 MB | 398 B | 19.30 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 34.46 ms | 36.81 ms | 15.68 ms | 21.54 ms | 52.9 MB | 398 B | 19.30 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 14.54 ms | 182.05 µs | 14.38 ms | 20.15 ms | 55.5 MB | 398 B | 20.17 ms as a whole process |  |
| Java `-Xint` | Purpose | 75.57 ms | 909.84 µs | 74.60 ms | 76.30 ms | 38.5 MB | 426 B | 17.05 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 9.66 ms | 122.17 µs | 9.55 ms | 12.39 ms | 42.4 MB | 426 B | 17.90 ms as a whole process |  |
| Wax | Normal | 18.07 ms | 99.36 µs | 17.86 ms | 18.04 ms | 3.2 MB | 1.2 KB | 161.33 µs cold, 333 ns warm; 2.76 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled |
| Luau (interpreter) | Normal | 27.64 ms | 512.21 µs | 27.00 ms | 27.15 ms | 4.8 MB | 981 B | 5.29 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 46.22 ms | 320.22 µs | 45.77 ms | 46.38 ms | 2.0 MB | 981 B | 2.46 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 1.54 ms | 13.40 µs | 1.53 ms | 1.80 ms | 2.3 MB | 981 B | 2.40 ms as a whole process |  |
| Node `--jitless` | Normal | 63.86 ms | 350.80 µs | 63.40 ms | 64.73 ms | 48.7 MB | 1.0 KB | 19.12 ms as a whole process |  |
| Node (JIT), from cold | Normal | 1.58 ms | 255.77 µs | 1.43 ms | 3.34 ms | 53.1 MB | 1.0 KB | 19.34 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 1.72 ms | 33.39 µs | 1.67 ms | 3.64 ms | 53.0 MB | 1.0 KB | 19.21 ms as a whole process |  |
| Java `-Xint` | Normal | 27.09 ms | 278.79 µs | 26.55 ms | 27.29 ms | 39.3 MB | 1.1 KB | 17.24 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 681.39 µs | 44.68 µs | 659.33 µs | 4.46 ms | 44.6 MB | 1.1 KB | 17.51 ms as a whole process |  |
| Wax | Ceil.source | 17.96 ms | 149.85 µs | 17.72 ms | 18.09 ms | 3.2 MB | 1.2 KB | 163.92 µs cold, 333 ns warm; 2.75 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 18.22 ms | 202.94 µs | 17.96 ms | 18.09 ms | 3.3 MB | 1.2 KB | 156.21 µs cold, 250 ns warm; 2.82 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.program | 17.70 ms | 70.14 µs | 17.59 ms | 17.84 ms | 2.9 MB | 1.2 KB | 155.54 µs cold, 208 ns warm; 2.83 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 17.79 ms | 202.09 µs | 17.41 ms | 17.73 ms | 3.0 MB | 1.2 KB | 136.33 µs cold, 208 ns warm; 2.70 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 27.82 ms | 592.13 µs | 27.08 ms | 27.22 ms | 4.9 MB | 981 B | 5.21 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 47.14 ms | 597.94 µs | 46.30 ms | 46.82 ms | 2.0 MB | 981 B | 2.57 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.54 ms | 26.75 µs | 1.51 ms | 1.69 ms | 2.3 MB | 981 B | 2.60 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 65.23 ms | 2.65 ms | 63.03 ms | 65.11 ms | 48.6 MB | 1.0 KB | 20.18 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 1.63 ms | 172.55 µs | 1.48 ms | 3.52 ms | 53.0 MB | 1.0 KB | 20.49 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 1.63 ms | 21.59 µs | 1.60 ms | 3.31 ms | 53.2 MB | 1.0 KB | 19.64 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 27.15 ms | 238.79 µs | 26.78 ms | 27.28 ms | 39.3 MB | 1.1 KB | 18.84 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 683.38 µs | 52.48 µs | 656.58 µs | 4.46 ms | 44.7 MB | 1.1 KB | 18.00 ms as a whole process | the Normal program stands in |

## fannkuch-redux, 9

Tests: array shuffling, `Int` maths. Purpose isolates reversing a list of 16 integers in place, 1,000,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 78.64 ms | 550.26 µs | 77.89 ms | 79.42 ms | 3.0 MB | 585 B | 111.04 µs cold, 250 ns warm; 2.78 ms as a whole process | 688 B counted by Wax; 280 B compiled |
| Luau (interpreter) | Purpose | 89.24 ms | 1.68 ms | 87.49 ms | 88.89 ms | 4.9 MB | 518 B | 5.51 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 53.47 ms | 456.48 µs | 52.78 ms | 53.25 ms | 1.9 MB | 518 B | 2.63 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 6.32 ms | 305.84 µs | 6.14 ms | 6.34 ms | 2.2 MB | 518 B | 2.55 ms as a whole process |  |
| Node `--jitless` | Purpose | 154.83 ms | 18.84 ms | 147.74 ms | 151.10 ms | 43.6 MB | 563 B | 19.52 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 3.67 ms | 33.20 µs | 3.62 ms | 4.83 ms | 49.5 MB | 563 B | 19.33 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 3.73 ms | 63.20 µs | 3.65 ms | 4.47 ms | 49.6 MB | 563 B | 20.76 ms as a whole process |  |
| Java `-Xint` | Purpose | 88.43 ms | 1.29 ms | 86.98 ms | 87.64 ms | 38.5 MB | 573 B | 17.20 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 3.39 ms | 363.51 µs | 2.57 ms | 5.87 ms | 42.0 MB | 573 B | 17.64 ms as a whole process |  |
| Wax | Normal | 99.26 ms | 375.74 µs | 98.85 ms | 100.44 ms | 3.3 MB | 1.8 KB | 171.88 µs cold, 292 ns warm; 2.78 ms as a whole process | 984 B counted by Wax; 664 B compiled |
| Luau (interpreter) | Normal | 216.57 ms | 2.25 ms | 210.43 ms | 218.72 ms | 4.8 MB | 1.7 KB | 5.51 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 148.47 ms | 462.12 µs | 147.99 ms | 146.37 ms | 2.0 MB | 1.7 KB | 2.44 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 47.71 ms | 267.83 µs | 47.31 ms | 48.53 ms | 2.3 MB | 1.7 KB | 2.47 ms as a whole process |  |
| Node `--jitless` | Normal | 157.65 ms | 422.73 µs | 156.91 ms | 160.94 ms | 45.5 MB | 1.7 KB | 19.46 ms as a whole process |  |
| Node (JIT), from cold | Normal | 14.81 ms | 688.04 µs | 14.38 ms | 19.38 ms | 52.1 MB | 1.7 KB | 19.85 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 15.24 ms | 449.77 µs | 14.90 ms | 16.79 ms | 52.1 MB | 1.7 KB | 20.18 ms as a whole process |  |
| Java `-Xint` | Normal | 120.74 ms | 613.71 µs | 120.04 ms | 122.49 ms | 51.2 MB | 1.7 KB | 17.58 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 12.93 ms | 205.15 µs | 12.64 ms | 19.44 ms | 143.7 MB | 1.7 KB | 20.71 ms as a whole process |  |
| Wax | Ceil.source | 105.66 ms | 13.57 ms | 99.39 ms | 103.04 ms | 3.2 MB | 1.8 KB | 196.96 µs cold, 542 ns warm; 2.90 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 101.42 ms | 1.02 ms | 99.98 ms | 100.98 ms | 3.2 MB | 1.8 KB | 162.88 µs cold, 333 ns warm; 2.82 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.program | 99.37 ms | 566.62 µs | 98.81 ms | 99.82 ms | 3.0 MB | 1.8 KB | 152.79 µs cold, 166 ns warm; 2.66 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 99.00 ms | 622.33 µs | 97.82 ms | 97.98 ms | 3.0 MB | 1.8 KB | 142.71 µs cold, 208 ns warm; 2.85 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 212.13 ms | 2.04 ms | 206.80 ms | 213.67 ms | 4.8 MB | 1.7 KB | 5.19 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 148.86 ms | 1.91 ms | 146.82 ms | 147.13 ms | 2.0 MB | 1.7 KB | 2.51 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 47.43 ms | 450.31 µs | 46.76 ms | 47.43 ms | 2.3 MB | 1.7 KB | 2.60 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 151.96 ms | 698.57 µs | 150.95 ms | 152.68 ms | 45.5 MB | 1.7 KB | 18.50 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 14.34 ms | 156.55 µs | 14.07 ms | 15.57 ms | 52.0 MB | 1.7 KB | 21.14 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 14.68 ms | 141.85 µs | 14.51 ms | 16.59 ms | 52.1 MB | 1.7 KB | 20.14 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 125.05 ms | 1.72 ms | 123.30 ms | 125.27 ms | 51.3 MB | 1.7 KB | 16.95 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 12.75 ms | 163.42 µs | 12.41 ms | 19.64 ms | 81.9 MB | 1.7 KB | 18.55 ms as a whole process | the Normal program stands in |

## word count, 500,000 words

Tests: `Dict` and `Text`. Purpose isolates looking up and counting 1,000 text keys in a `Dict`, 5,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 61.62 ms | 963.23 µs | 60.22 ms | 61.91 ms | 3.6 MB | 527 B | 119.88 µs cold, 417 ns warm; 2.65 ms as a whole process | 162.0 KB counted by Wax; 328 B compiled |
| Luau (interpreter) | Purpose | 63.18 ms | 287.56 µs | 62.71 ms | 62.84 ms | 4.8 MB | 540 B | 5.19 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 31.03 ms | 1.43 ms | 29.25 ms | 30.92 ms | 2.2 MB | 540 B | 2.38 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 4.53 ms | 31.31 µs | 4.48 ms | 4.89 ms | 2.4 MB | 540 B | 2.54 ms as a whole process |  |
| Node `--jitless` | Purpose | 239.13 ms | 713.53 µs | 238.23 ms | 244.78 ms | 48.7 MB | 514 B | 18.88 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 92.53 ms | 24.64 ms | 70.13 ms | 92.88 ms | 52.7 MB | 514 B | 19.46 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 66.45 ms | 646.75 µs | 65.61 ms | 88.71 ms | 52.9 MB | 514 B | 19.10 ms as a whole process |  |
| Java `-Xint` | Purpose | 1932.44 ms | 7.89 ms | 1912.26 ms | 1960.08 ms | 53.7 MB | 588 B | 17.02 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 35.74 ms | 561.82 µs | 35.02 ms | 63.64 ms | 156.7 MB | 588 B | 17.43 ms as a whole process |  |
| Wax | Normal | 24.78 ms | 85.21 µs | 24.61 ms | 24.70 ms | 4.2 MB | 532 B | 117.71 µs cold, 375 ns warm; 2.51 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled |
| Luau (interpreter) | Normal | 30.30 ms | 240.00 µs | 29.72 ms | 30.29 ms | 6.0 MB | 478 B | 5.00 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 30.63 ms | 875.76 µs | 29.18 ms | 31.96 ms | 3.1 MB | 478 B | 2.36 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 12.28 ms | 349.93 µs | 11.79 ms | 12.32 ms | 3.4 MB | 478 B | 2.35 ms as a whole process |  |
| Node `--jitless` | Normal | 50.68 ms | 233.93 µs | 50.44 ms | 52.27 ms | 56.7 MB | 477 B | 19.01 ms as a whole process |  |
| Node (JIT), from cold | Normal | 35.56 ms | 305.85 µs | 35.07 ms | 35.95 ms | 62.4 MB | 477 B | 18.96 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 35.11 ms | 182.12 µs | 34.87 ms | 35.75 ms | 88.4 MB | 477 B | 19.17 ms as a whole process |  |
| Java `-Xint` | Normal | 807.41 ms | 2.44 ms | 805.47 ms | 817.56 ms | 54.1 MB | 527 B | 16.96 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 14.65 ms | 176.41 µs | 14.40 ms | 32.13 ms | 159.4 MB | 527 B | 17.34 ms as a whole process |  |
| Wax | Ceil.source | 24.81 ms | 87.50 µs | 24.70 ms | 24.87 ms | 4.2 MB | 532 B | 114.12 µs cold, 542 ns warm; 2.66 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 24.54 ms | 119.75 µs | 24.38 ms | 24.58 ms | 4.3 MB | 532 B | 111.50 µs cold, 334 ns warm; 2.64 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.program | 22.72 ms | 107.23 µs | 22.54 ms | 22.68 ms | 4.1 MB | 532 B | 101.21 µs cold, 208 ns warm; 2.65 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 21.84 ms | 85.71 µs | 21.70 ms | 21.51 ms | 4.1 MB | 532 B | 90.58 µs cold, 291 ns warm; 2.70 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 30.27 ms | 116.62 µs | 30.11 ms | 30.22 ms | 6.0 MB | 478 B | 5.15 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 31.32 ms | 283.86 µs | 30.68 ms | 29.23 ms | 3.1 MB | 478 B | 2.53 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 12.36 ms | 398.77 µs | 11.77 ms | 12.51 ms | 3.4 MB | 478 B | 2.50 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 51.52 ms | 164.47 µs | 51.33 ms | 52.89 ms | 56.8 MB | 477 B | 18.73 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 35.39 ms | 190.63 µs | 35.11 ms | 36.15 ms | 62.7 MB | 477 B | 18.97 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 35.03 ms | 383.14 µs | 34.65 ms | 35.95 ms | 88.9 MB | 477 B | 18.81 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 810.31 ms | 3.55 ms | 806.39 ms | 820.57 ms | 51.6 MB | 527 B | 16.64 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 14.73 ms | 187.10 µs | 14.53 ms | 31.99 ms | 159.4 MB | 527 B | 17.38 ms as a whole process | the Normal program stands in |

## text building, 20,000 joins

Tests: joining text many times. Purpose isolates one text growing by two characters, 30,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 300.23 µs | 6.67 µs | 293.21 µs | 334.96 µs | 3.3 MB | 213 B | 87.92 µs cold, 416 ns warm; 2.59 ms as a whole process | 64.6 KB counted by Wax; 96 B compiled |
| Luau (interpreter) | Purpose | 143.30 ms | 607.73 µs | 142.75 ms | 146.03 ms | 9.7 MB | 195 B | 4.97 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 31.94 ms | 48.84 µs | 31.86 ms | 31.17 ms | 3.6 MB | 195 B | 2.32 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 20.78 ms | 70.69 µs | 20.67 ms | 20.95 ms | 3.7 MB | 195 B | 2.29 ms as a whole process |  |
| Node `--jitless` | Purpose | 378.58 µs | 142.72 µs | 238.92 µs | 999.92 µs | 52.7 MB | 223 B | 18.74 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 214.93 µs | 144.06 µs | 89.96 µs | 888.04 µs | 57.8 MB | 223 B | 18.67 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 171.78 µs | 163.48 µs | 56.00 µs | 931.12 µs | 58.5 MB | 223 B | 19.04 ms as a whole process |  |
| Java `-Xint` | Purpose | 102.04 ms | 285.43 µs | 101.46 ms | 123.72 ms | 398.9 MB | 234 B | 16.67 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 26.30 ms | 209.08 µs | 26.07 ms | 52.09 ms | 1 GB | 234 B | 17.25 ms as a whole process |  |
| Wax | Normal | 338.28 µs | 5.91 µs | 332.96 µs | 355.29 µs | 3.5 MB | 180 B | 85.75 µs cold, 416 ns warm; 2.61 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled |
| Luau (interpreter) | Normal | 165.49 ms | 6.71 ms | 160.34 ms | 163.18 ms | 12.5 MB | 138 B | 5.21 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 41.51 ms | 445.97 µs | 41.01 ms | 41.58 ms | 4.9 MB | 138 B | 2.54 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 19.64 ms | 305.23 µs | 19.35 ms | 19.50 ms | 5.1 MB | 138 B | 2.44 ms as a whole process |  |
| Node `--jitless` | Normal | 511.90 µs | 343.74 µs | 261.12 µs | 1.14 ms | 61.6 MB | 155 B | 19.14 ms as a whole process |  |
| Node (JIT), from cold | Normal | 501.68 µs | 484.48 µs | 123.58 µs | 1.05 ms | 65.3 MB | 155 B | 18.77 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 278.39 µs | 329.70 µs | 122.25 µs | 1.04 ms | 69.5 MB | 155 B | 18.45 ms as a whole process |  |
| Java `-Xint` | Normal | 114.13 ms | 330.38 µs | 113.76 ms | 138.33 ms | 399.1 MB | 169 B | 16.74 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 32.37 ms | 249.71 µs | 32.16 ms | 60.15 ms | 1 GB | 169 B | 17.23 ms as a whole process |  |
| Wax | Ceil.source | 340.85 µs | 4.83 µs | 335.29 µs | 365.21 µs | 3.5 MB | 180 B | 87.50 µs cold, 417 ns warm; 2.57 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 339.54 µs | 2.87 µs | 336.08 µs | 377.21 µs | 3.5 MB | 180 B | 80.42 µs cold, 375 ns warm; 2.43 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.program | 285.60 µs | 3.55 µs | 282.00 µs | 324.88 µs | 3.2 MB | 180 B | 65.88 µs cold, 292 ns warm; 2.58 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 284.88 µs | 9.71 µs | 277.92 µs | 306.83 µs | 3.2 MB | 180 B | 65.04 µs cold, 291 ns warm; 2.60 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 161.96 ms | 261.64 µs | 161.55 ms | 163.70 ms | 11.4 MB | 138 B | 5.19 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 42.58 ms | 420.44 µs | 42.00 ms | 41.86 ms | 5.0 MB | 138 B | 2.53 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 19.43 ms | 289.25 µs | 19.12 ms | 20.19 ms | 5.3 MB | 138 B | 2.43 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 526.86 µs | 340.60 µs | 289.75 µs | 1.08 ms | 61.6 MB | 155 B | 18.82 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 493.82 µs | 481.22 µs | 126.33 µs | 1.04 ms | 65.3 MB | 155 B | 18.82 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 271.15 µs | 318.35 µs | 122.83 µs | 1.07 ms | 69.3 MB | 155 B | 18.28 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 11.02 ms | 133.55 µs | 10.88 ms | 10.97 ms | 42.4 MB | 322 B | 16.73 ms as a whole process |  |
| Java (JIT), warmed up | Ceil.source | 113.86 µs | 71.49 µs | 84.25 µs | 1.51 ms | 53.9 MB | 322 B | 17.40 ms as a whole process |  |

## binary-trees, depth 14

Tests: making and dropping heap values (joined by D72). Purpose isolates making and dropping a tree 10 deep, 2,000 times, never reading it.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 81.89 ms | 996.61 µs | 80.55 ms | 81.63 ms | 3.2 MB | 513 B | 113.75 µs cold, 333 ns warm; 2.66 ms as a whole process | 65.9 KB counted by Wax; 216 B compiled |
| Luau (interpreter) | Purpose | 93.98 ms | 318.83 µs | 93.31 ms | 94.33 ms | 4.8 MB | 411 B | 5.06 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 118.23 ms | 1.14 ms | 115.16 ms | 118.51 ms | 2.6 MB | 411 B | 2.35 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 93.39 ms | 1.96 ms | 90.03 ms | 90.83 ms | 2.9 MB | 411 B | 2.36 ms as a whole process |  |
| Node `--jitless` | Purpose | 76.37 ms | 335.77 µs | 76.01 ms | 79.68 ms | 59.7 MB | 444 B | 18.51 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 10.62 ms | 425.85 µs | 10.17 ms | 13.01 ms | 65.9 MB | 444 B | 19.27 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 10.41 ms | 623.67 µs | 10.06 ms | 13.01 ms | 114.9 MB | 444 B | 19.40 ms as a whole process |  |
| Java `-Xint` | Purpose | 150.77 ms | 687.42 µs | 149.70 ms | 151.32 ms | 70.1 MB | 595 B | 16.88 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 10.24 ms | 220.35 µs | 10.03 ms | 15.11 ms | 401.8 MB | 595 B | 17.70 ms as a whole process |  |
| Wax | Normal | 101.91 ms | 728.20 µs | 101.09 ms | 103.22 ms | 7.8 MB | 948 B | 155.83 µs cold, 292 ns warm; 2.81 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled |
| Luau (interpreter) | Normal | 135.97 ms | 1.48 ms | 133.91 ms | 133.84 ms | 40.3 MB | 799 B | 5.26 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 128.81 ms | 1.05 ms | 126.90 ms | 127.95 ms | 39.5 MB | 799 B | 2.56 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 82.15 ms | 925.20 µs | 80.45 ms | 83.97 ms | 44.2 MB | 799 B | 2.50 ms as a whole process |  |
| Node `--jitless` | Normal | 113.89 ms | 1.73 ms | 112.23 ms | 116.90 ms | 213.5 MB | 878 B | 19.53 ms as a whole process |  |
| Node (JIT), from cold | Normal | 14.24 ms | 925.68 µs | 13.27 ms | 16.92 ms | 129.6 MB | 878 B | 19.20 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 13.71 ms | 94.99 µs | 13.60 ms | 16.74 ms | 224.1 MB | 878 B | 20.15 ms as a whole process |  |
| Java `-Xint` | Normal | 174.65 ms | 21.25 ms | 158.79 ms | 168.67 ms | 106.0 MB | 1.0 KB | 17.73 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 9.73 ms | 216.94 µs | 9.54 ms | 18.85 ms | 518.6 MB | 1.0 KB | 17.51 ms as a whole process |  |
| Wax | Ceil.source | 101.48 ms | 672.06 µs | 100.33 ms | 102.88 ms | 7.8 MB | 948 B | 139.46 µs cold, 292 ns warm; 2.77 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 98.69 ms | 1.30 ms | 97.12 ms | 98.61 ms | 7.8 MB | 948 B | 132.79 µs cold, 250 ns warm; 2.77 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.program | 96.32 ms | 445.07 µs | 95.86 ms | 97.54 ms | 7.6 MB | 948 B | 112.71 µs cold, 125 ns warm; 2.54 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 94.14 ms | 1.11 ms | 92.33 ms | 97.11 ms | 7.5 MB | 948 B | 110.46 µs cold, 83 ns warm; 2.63 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 130.04 ms | 6.19 ms | 125.76 ms | 128.19 ms | 42.3 MB | 799 B | 5.40 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 127.98 ms | 851.01 µs | 127.03 ms | 130.80 ms | 38.8 MB | 799 B | 2.69 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 81.39 ms | 728.97 µs | 80.39 ms | 81.10 ms | 40.7 MB | 799 B | 2.53 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 115.98 ms | 1.87 ms | 113.90 ms | 117.13 ms | 213.5 MB | 878 B | 18.48 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 14.21 ms | 915.17 µs | 13.28 ms | 16.99 ms | 129.9 MB | 878 B | 18.90 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 13.30 ms | 42.69 µs | 13.24 ms | 16.83 ms | 224.3 MB | 878 B | 18.86 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 159.43 ms | 809.41 µs | 158.10 ms | 163.81 ms | 86.8 MB | 1.0 KB | 16.91 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 9.75 ms | 275.53 µs | 9.52 ms | 17.07 ms | 518.3 MB | 1.0 KB | 17.37 ms as a whole process | the Normal program stands in |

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
| Wax | Normal | 1081.07 ms | 4.58 ms | 1073.61 ms | 1049.20 ms | 7.0 MB | 5.8 KB | 393.21 µs cold, 541 ns warm; 2.99 ms as a whole process | 2.3 MB counted by Wax; 3.2 KB compiled |
| Luau (interpreter) | Normal | 1316.28 ms | 44.91 ms | 1271.05 ms | 1287.66 ms | 23.5 MB | 5.0 KB | 5.33 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 1487.78 ms | 23.30 ms | 1457.12 ms | 1447.96 ms | 14.6 MB | 5.0 KB | 2.67 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 567.90 ms | 12.10 ms | 555.04 ms | 582.62 ms | 19.6 MB | 5.0 KB | 2.56 ms as a whole process |  |

Wax takes 82% of Luau's interpreter's time here, for reference: D184 sets no goal.

## 1,000 patrolling scripts

Tests: loading, pausing, footprint. Each script is loaded from its own copy of the same text and paused in its patrol; then every one is resumed 100 times, and then a procedure of each is called 100 times. Purpose isolates pausing: one script, resumed 1000000 times. Each row is 10 whole processes. Loading is timed three ways: every script from a text of its own, so that nothing compiled is reused; every script from the same text, where Wax reuses what it compiled, and the other engines compile once and make each script from that; and every script from a compiled file of its own, a `.waxc` for Wax and `string.dump`'s bytecode, as `luajit -b` writes it, for LuaJIT (D171). Wax frees each script loaded from a text or a file of its own inside its timing, before loading the next.

| Engine | Kind | Load, each from its own text | Load, each from the same text | Load, each from a compiled file (D141) | Resume, each | Call, each | Memory, each script | Peak memory | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 78.78 µs (±5.81 µs, least 72.17 µs) | 25.69 µs (±7.62 µs, least 19.08 µs) | 13.87 µs (±9.25 µs, least 9.08 µs) | 19 ns (±0 ns, least 19 ns) | 38 ns (±0 ns, least 38 ns) | 512 B | 4.5 MB | counted by Wax |
| Luau (interpreter) | Purpose | 10.08 µs (±746 ns, least 8.92 µs) | 16.95 µs (±529 ns, least 15.71 µs) | ? | 41 ns (±1 ns, least 39 ns) | 20 ns (±2 ns, least 18 ns) | 3.0 KB | 4.9 MB | the engine's own heap |
| LuaJIT `-joff` | Purpose | 3.70 µs (±483 ns, least 3.00 µs) | 6.80 µs (±1.69 µs, least 5.00 µs) | 1.20 µs (±422 ns, least 1.00 µs) | 22 ns (±1 ns, least 21 ns) | 14 ns (±1 ns, least 12 ns) | 1.2 KB | 1.9 MB | the engine's own heap |
| LuaJIT (JIT) | Purpose | 3.80 µs (±789 ns, least 3.00 µs) | 7.20 µs (±1.99 µs, least 5.00 µs) | 1.10 µs (±568 ns, least 0 ns) | 13 ns (±0 ns, least 13 ns) | 0 ns (±0 ns, least 0 ns) | 1.2 KB | 2.2 MB | the engine's own heap |
| Node `--jitless` | Purpose | 32.76 µs (±7.76 µs, least 20.38 µs) | 66.23 µs (±74.76 µs, least 36.67 µs) | ? | 57 ns (±1 ns, least 55 ns) | 30 ns (±0 ns, least 29 ns) | 0 B | 46.0 MB | the engine's own heap |
| Node (JIT) | Purpose | 36.83 µs (±8.15 µs, least 20.79 µs) | 42.26 µs (±2.86 µs, least 37.62 µs) | ? | 9 ns (±0 ns, least 9 ns) | 2 ns (±0 ns, least 2 ns) | 0 B | 53.1 MB | the engine's own heap |
| Wax | Normal | 4.67 µs (±134 ns, least 4.56 µs) | 182 ns (±9 ns, least 167 ns) | 544 ns (±9 ns, least 535 ns) | 21 ns (±1 ns, least 20 ns) | 38 ns (±1 ns, least 37 ns) | 512 B | 10.5 MB | counted by Wax |
| Luau (interpreter) | Normal | 4.87 µs (±125 ns, least 4.70 µs) | 198 ns (±13 ns, least 182 ns) | ? | 35 ns (±2 ns, least 33 ns) | 18 ns (±1 ns, least 17 ns) | 2.0 KB | 6.3 MB | the engine's own heap |
| LuaJIT `-joff` | Normal | 1.81 µs (±31 ns, least 1.75 µs) | 188 ns (±10 ns, least 172 ns) | 296 ns (±14 ns, least 280 ns) | 28 ns (±2 ns, least 27 ns) | 16 ns (±3 ns, least 13 ns) | 1.0 KB | 5.2 MB | the engine's own heap |
| LuaJIT (JIT) | Normal | 1.88 µs (±45 ns, least 1.81 µs) | 378 ns (±58 ns, least 347 ns) | 482 ns (±124 ns, least 246 ns) | 100 ns (±4 ns, least 93 ns) | 111 ns (±15 ns, least 101 ns) | 1.0 KB | 6.0 MB | the engine's own heap |
| Node `--jitless` | Normal | 1.17 µs (±47 ns, least 1.12 µs) | 729 ns (±96 ns, least 667 ns) | ? | 52 ns (±3 ns, least 49 ns) | 24 ns (±1 ns, least 23 ns) | 643 B | 48.8 MB | the engine's own heap |
| Node (JIT) | Normal | 1.13 µs (±27 ns, least 1.10 µs) | 699 ns (±46 ns, least 660 ns) | ? | 22 ns (±1 ns, least 22 ns) | 7 ns (±1 ns, least 6 ns) | 643 B | 56.0 MB | the engine's own heap |
| Wax | Ceil.source | 4.67 µs (±176 ns, least 4.47 µs) | 168 ns (±11 ns, least 150 ns) | 550 ns (±19 ns, least 534 ns) | 20 ns (±0 ns, least 20 ns) | 38 ns (±0 ns, least 37 ns) | 512 B | 10.5 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.machine | 4.61 µs (±61 ns, least 4.55 µs) | 166 ns (±11 ns, least 152 ns) | 558 ns (±20 ns, least 535 ns) | 21 ns (±0 ns, least 20 ns) | 38 ns (±0 ns, least 37 ns) | 512 B | 10.4 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.program | 3.94 µs (±43 ns, least 3.86 µs) | 144 ns (±7 ns, least 133 ns) | 480 ns (±15 ns, least 461 ns) | 17 ns (±0 ns, least 17 ns) | 34 ns (±0 ns, least 34 ns) | 512 B | 10.2 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.machine.program | 3.93 µs (±66 ns, least 3.84 µs) | 152 ns (±11 ns, least 142 ns) | 471 ns (±16 ns, least 453 ns) | 17 ns (±0 ns, least 17 ns) | 34 ns (±0 ns, least 34 ns) | 512 B | 10.2 MB | counted by Wax; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 4.83 µs (±110 ns, least 4.65 µs) | 192 ns (±9 ns, least 176 ns) | ? | 34 ns (±1 ns, least 33 ns) | 18 ns (±1 ns, least 17 ns) | 2.0 KB | 6.3 MB | the engine's own heap; the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 1.80 µs (±35 ns, least 1.76 µs) | 180 ns (±6 ns, least 173 ns) | 281 ns (±8 ns, least 267 ns) | 27 ns (±1 ns, least 26 ns) | 14 ns (±1 ns, least 12 ns) | 1.0 KB | 5.2 MB | the engine's own heap; the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.81 µs (±19 ns, least 1.77 µs) | 379 ns (±51 ns, least 332 ns) | 473 ns (±82 ns, least 245 ns) | 96 ns (±6 ns, least 90 ns) | 106 ns (±14 ns, least 98 ns) | 1.0 KB | 6.1 MB | the engine's own heap; the Normal program stands in |
| Node `--jitless` | Ceil.source | 1.16 µs (±15 ns, least 1.14 µs) | 676 ns (±17 ns, least 652 ns) | ? | 50 ns (±1 ns, least 49 ns) | 23 ns (±1 ns, least 23 ns) | 643 B | 48.8 MB | the engine's own heap; the Normal program stands in |
| Node (JIT) | Ceil.source | 1.11 µs (±15 ns, least 1.08 µs) | 665 ns (±15 ns, least 634 ns) | ? | 22 ns (±1 ns, least 21 ns) | 7 ns (±0 ns, least 6 ns) | 643 B | 56.0 MB | the engine's own heap; the Normal program stands in |

## What Wax's checks cost (Purpose)

D58 asks for the cost of Wax's checks to be measured, not guessed. Each row runs a Normal program on a build of the VM with one kind of check left out. Those builds exist only for this table: a script never runs without its checks (D17).

| Benchmark | With every check | Without the-float-check |
|---|---|---|
| `fib(32)`, recursive | 33.16 ms | 32.42 ms (-2.2%) |
| n-body, 100,000 steps | 54.23 ms | 50.71 ms (-6.5%) |
| spectral-norm, size 200 | 18.05 ms | 17.75 ms (-1.7%) |
| fannkuch-redux, 9 | 99.65 ms | 101.31 ms (+1.7%) |
| word count, 500,000 words | 24.66 ms | 24.96 ms (+1.2%) |
| text building, 20,000 joins | 345.03 µs | 343.27 µs (-0.5%) |
| binary-trees, depth 14 | 102.17 ms | 101.56 ms (-0.6%) |

## The big number types, one operation at a time (Purpose)

The fixed set of the big-number speed job: each type's operations on numbers of each size, over and over, with the same programs in Wax (`bench/programs/bignum.TYPE.wax`), in Python (`bignum.TYPE.py`, with `int`, or `decimal` set to decimal128's rules for `Decimal` and with room for every digit for `HugeDecimal`) and, for `HugeInt`, in `gmpy2` for reference. Sizes are in digits; a `Decimal` holds 34 at most. Python is the bar; `gmpy2` has no target.

| Type | Operation | Digits | Wax mean | Wax least | Python mean | Python least | `gmpy2` mean | Wax's share of Python's time |
|---|---|---|---|---|---|---|---|---|
| `HugeInt` | adding | 18 | 88.02 ms | 87.15 ms | 47.05 ms | 46.43 ms | 59.80 ms | 187% |
| `HugeInt` | adding | 300 | 94.77 ms | 93.49 ms | 54.38 ms | 54.07 ms | 37.61 ms | 174% |
| `HugeInt` | adding | 3000 | 89.49 ms | 89.01 ms | 92.89 ms | 92.48 ms | 20.83 ms | 96% |
| `HugeInt` | multiplying | 18 | 89.30 ms | 89.08 ms | 84.89 ms | 84.26 ms | 77.66 ms | 105% |
| `HugeInt` | multiplying | 300 | 83.54 ms | 83.26 ms | 90.91 ms | 90.41 ms | 13.64 ms | 92% |
| `HugeInt` | multiplying | 3000 | 53.10 ms | 52.98 ms | 55.82 ms | 54.72 ms | 5.47 ms | 95% |
| `HugeInt` | dividing | 18 | 137.79 ms | 137.14 ms | 153.95 ms | 148.88 ms | 100.25 ms | 90% |
| `HugeInt` | dividing | 300 | 158.14 ms | 157.35 ms | 196.86 ms | 196.38 ms | 32.24 ms | 80% |
| `HugeInt` | dividing | 3000 | 128.35 ms | 127.87 ms | 130.75 ms | 130.42 ms | 12.47 ms | 98% |
| `HugeInt` | powers | 18 | 99.61 ms | 98.86 ms | 156.63 ms | 153.75 ms | 178.15 ms | 64% |
| `HugeInt` | powers | 300 | 39.43 ms | 38.99 ms | 39.11 ms | 38.88 ms | 13.47 ms | 101% |
| `HugeInt` | powers | 3000 | 20.73 ms | 20.60 ms | 16.75 ms | 16.65 ms | 2.28 ms | 124% |
| `HugeInt` | showing as text | 18 | 131.42 ms | 130.72 ms | 155.41 ms | 154.58 ms | 211.09 ms | 85% |
| `HugeInt` | showing as text | 300 | 140.42 ms | 140.15 ms | 115.54 ms | 114.91 ms | 69.66 ms | 122% |
| `HugeInt` | showing as text | 3000 | 80.17 ms | 79.67 ms | 126.78 ms | 125.22 ms | 15.42 ms | 63% |
| `Decimal` | adding | 6 | 62.80 ms | 61.86 ms | 66.56 ms | 64.48 ms | – | 94% |
| `Decimal` | adding | 34 | 64.87 ms | 64.51 ms | 67.01 ms | 66.22 ms | – | 97% |
| `Decimal` | multiplying | 6 | 31.66 ms | 31.29 ms | 35.84 ms | 35.33 ms | – | 88% |
| `Decimal` | multiplying | 34 | 77.59 ms | 76.25 ms | 50.22 ms | 49.44 ms | – | 154% |
| `Decimal` | dividing | 6 | 80.17 ms | 79.76 ms | 61.65 ms | 56.89 ms | – | 130% |
| `Decimal` | dividing | 34 | 93.66 ms | 92.67 ms | 114.92 ms | 113.99 ms | – | 82% |
| `Decimal` | powers | 6 | 84.01 ms | 83.74 ms | 103.97 ms | 103.49 ms | – | 81% |
| `Decimal` | powers | 34 | 196.43 ms | 195.69 ms | 183.81 ms | 182.09 ms | – | 107% |
| `Decimal` | showing as text | 6 | 37.62 ms | 37.13 ms | 47.45 ms | 41.01 ms | – | 79% |
| `Decimal` | showing as text | 34 | 68.61 ms | 68.21 ms | 70.70 ms | 70.18 ms | – | 97% |
| `HugeDecimal` | adding | 18 | 105.00 ms | 104.71 ms | 115.09 ms | 114.07 ms | – | 91% |
| `HugeDecimal` | adding | 300 | 106.45 ms | 105.67 ms | 95.68 ms | 95.35 ms | – | 111% |
| `HugeDecimal` | adding | 3000 | 91.18 ms | 90.98 ms | 69.39 ms | 69.17 ms | – | 131% |
| `HugeDecimal` | multiplying | 18 | 90.47 ms | 89.75 ms | 131.88 ms | 129.87 ms | – | 69% |
| `HugeDecimal` | multiplying | 300 | 86.38 ms | 85.79 ms | 100.04 ms | 99.31 ms | – | 86% |
| `HugeDecimal` | multiplying | 3000 | 52.73 ms | 52.65 ms | 148.23 ms | 147.70 ms | – | 36% |
| `HugeDecimal` | dividing | 18 | 325.46 ms | 319.36 ms | 375.11 ms | 362.65 ms | – | 87% |
| `HugeDecimal` | dividing | 300 | 190.33 ms | 189.11 ms | 1116.01 ms | 1091.25 ms | – | 17% |
| `HugeDecimal` | dividing | 3000 | 131.69 ms | 130.57 ms | 1168.28 ms | 1162.60 ms | – | 11% |
| `HugeDecimal` | powers | 18 | 102.83 ms | 102.44 ms | 350.49 ms | 348.42 ms | – | 29% |
| `HugeDecimal` | powers | 300 | 48.54 ms | 48.21 ms | 73.70 ms | 73.24 ms | – | 66% |
| `HugeDecimal` | powers | 3000 | 23.85 ms | 23.72 ms | 51.77 ms | 50.95 ms | – | 46% |
| `HugeDecimal` | showing as text | 18 | 198.38 ms | 197.72 ms | 204.56 ms | 203.49 ms | – | 97% |
| `HugeDecimal` | showing as text | 300 | 137.15 ms | 136.20 ms | 38.39 ms | 38.08 ms | – | 357% |
| `HugeDecimal` | showing as text | 3000 | 79.90 ms | 79.73 ms | 4.05 ms | 4.03 ms | – | 1971% |

## The big number types against Python (D155, D159), Normal

Python's built-ins are the bar: `int` for `HugeInt`, and `decimal` for `Decimal` (set to decimal128's rules) and `HugeDecimal` (with room for every digit, so it's exact). `gmpy2`, Python's binding to GMP, is shown for reference, with no target; it has no decimal type, so it runs the `HugeInt` programs only. The `Float` row shows what exactness costs.

| Program | Wax mean | Wax deviation | Wax least | Wax peak memory | Python mean | Python least | `gmpy2` mean |
|---|---|---|---|---|---|---|---|
| `HugeInt`: 3000 factorial, 9,131 digits | 1.34 ms | 36.50 µs | 1.28 ms | 3.7 MB | 1.60 ms | 1.56 ms | 294.79 µs |
| `HugeInt`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.43 ms | 13.07 µs | 1.41 ms | 3.5 MB | 1.53 ms | 1.50 ms | 1.10 ms |
| `Decimal`: 1,000,000 prices summed with tax, then split three ways | 119.08 ms | 255.31 µs | 118.83 ms | 3.1 MB | 164.62 ms | 163.76 ms | – |
| `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 68.72 ms | 246.33 µs | 68.30 ms | 3.1 MB | 82.46 ms | 82.02 ms | – |
| `HugeDecimal`: 2,000 years of exact 5% interest, 4,048 digits | 423.10 µs | 7.21 µs | 412.12 µs | 3.5 MB | 905.70 µs | 875.71 µs | – |
| `HugeDecimal`: the money sums, kept exactly | 81.78 ms | 1.56 ms | 78.06 ms | 3.1 MB | 167.86 ms | 164.08 ms | – |
| the money sums in `Float`s, as a yardstick | 10.75 ms | 200.81 µs | 10.39 ms | 3.0 MB | – | – | – |

## Door calls through C (D136, D152), Purpose

A loop calling a host door 1,000,000 times, each call handing it two integers it multiplies and adds to a total; the time is the best of seven runs, divided by the calls. Wax's door is written in C, through Wax's C API (`crates/wax-c/tests/api_test.c`), and in Rust, which the C API aims to match. `LuaJIT`'s is a C function registered with its C API, reading its numbers with `luaL_checkinteger`, as Wax's door checks their kinds (`bench/drivers/doors.luajit.c`). Luau's C library isn't installed here, so it has no row.

| Engine | Door written in | Each call | Notes |
|---|---|---|---|
| Wax | C | 11 ns | |
| Wax | Rust | 8 ns | |
| LuaJIT `-joff` | C | 7 ns | |
| LuaJIT (JIT) | C | 7 ns | |
