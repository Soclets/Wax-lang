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
- **How busy the machine was** (load averages over 1, 5 and 15 minutes): `{ 2.90 3.70 3.90 }` before, `{ 2.83 2.89 3.37 }` after. Other sessions were working on this machine during the run.
- **Runs:** each row is one process; `run` is called once (the first run), twice more to warm up, then 10 times, timed. The warmed-up Node and Java rows warm up 30 times instead; the from-cold Node row not at all.
- **Peak memory** is the whole process's, as the system reports it. **Load** is how long loading the script takes: inside the process for Wax (cold, then warm, when Wax reuses what it compiled for the same text), and as a whole process that starts, loads and stops for every engine.
- **Kinds:** Purpose isolates one thing; Normal is written plainly; Ceil is tuned. `Ceil.source` runs the tuned program on the usual build. `Ceil.machine` builds Wax's VM for this exact CPU, `Ceil.program` builds it with a profile of the benchmarks' own run, and `Ceil.machine.program` does both; a script is never compiled for a CPU (D46), so those apply to the VM. Luau, LuaJIT, Node and Java are the installed builds in every kind.

## D57's goals, judged Normal against Normal (D58)

| Goal | Benchmark | Wax | Against | Verdict |
|---|---|---|---|---|
| 1. Faster than Luau's interpreter | `fib(32)`, recursive | 31.30 ms | 72.02 ms | **met**: Wax takes 43% of its time |
| 1. Faster than Luau's interpreter | n-body, 100,000 steps | 53.11 ms | 71.15 ms | **met**: Wax takes 75% of its time |
| 1. Faster than Luau's interpreter | spectral-norm, size 200 | 18.83 ms | 27.30 ms | **met**: Wax takes 69% of its time |
| 1. Faster than Luau's interpreter | fannkuch-redux, 9 | 99.14 ms | 215.46 ms | **met**: Wax takes 46% of its time |
| 1. Faster than Luau's interpreter | word count, 500,000 words | 24.56 ms | 29.76 ms | **met**: Wax takes 83% of its time |
| 1. Faster than Luau's interpreter | text building, 20,000 joins | 331.73 µs | 167.33 ms | **met**: Wax takes 0.2% of its time |
| 1. Faster than Luau's interpreter | binary-trees, depth 14 | 105.88 ms | 143.72 ms | **met**: Wax takes 74% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.28 ms | 3.54 ms | **met**: Wax takes 64% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, resuming each | 21 ns | 33 ns | **met**: Wax takes 63% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from the same text | 168 ns | 186 ns | **met**: Wax takes 90% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from a text of its own | 4.75 µs | 4.76 µs | **met**: Wax takes 100% of its time |
| 1. Faster than LuaJIT's interpreter | `fib(32)`, recursive | 31.30 ms | 35.08 ms | **met**: Wax takes 89% of its time |
| 1. Faster than LuaJIT's interpreter | n-body, 100,000 steps | 53.11 ms | 72.23 ms | **met**: Wax takes 74% of its time |
| 1. Faster than LuaJIT's interpreter | spectral-norm, size 200 | 18.83 ms | 46.72 ms | **met**: Wax takes 40% of its time |
| 1. Faster than LuaJIT's interpreter | fannkuch-redux, 9 | 99.14 ms | 145.86 ms | **met**: Wax takes 68% of its time |
| 1. Faster than LuaJIT's interpreter | word count, 500,000 words | 24.56 ms | 31.45 ms | **met**: Wax takes 78% of its time |
| 1. Faster than LuaJIT's interpreter | text building, 20,000 joins | 331.73 µs | 42.28 ms | **met**: Wax takes 0.8% of its time |
| 1. Faster than LuaJIT's interpreter | binary-trees, depth 14 | 105.88 ms | 128.36 ms | **met**: Wax takes 82% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.28 ms | 2.86 ms | **met**: Wax takes 80% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, resuming each | 21 ns | 27 ns | **met**: Wax takes 79% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from the same text | 168 ns | 178 ns | **met**: Wax takes 94% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from a text of its own | 4.75 µs | 1.78 µs | for reference, no target (D150) |
| D171, D176. Within twice LuaJIT loading its own bytecode | patrolling scripts, loading each from a compiled file of its own | 531 ns | 281 ns | **met**: Wax takes 189% of its time |
| D176. Loading the same compiled file again | patrolling scripts, each loaded from one `.waxc` file, reusing what was verified | 132 ns | | for reference, no target |
| D171. Checking a `.waxc` file's signature, once per file | patrolling scripts, loading each signed file of its own, signature checked | 39.31 µs | | for reference, no target |
| D152. A door call through C as fast as a Rust door | 1,000,000 door calls from a loop | 12 ns | a Rust door: 9 ns; LuaJIT's C API: 7 ns | an aim, no target: 1.4× a Rust door's time |
| D155. Faster than Python's built-ins | `HugeInt`: 3000 factorial, 9,131 digits | 1.33 ms | 1.60 ms | **met**: Wax takes 83% of its time |
| D155. Faster than Python's built-ins | `HugeInt`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.41 ms | 1.54 ms | **met**: Wax takes 91% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 prices summed with tax, then split three ways | 118.74 ms | 163.97 ms | **met**: Wax takes 72% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 67.75 ms | 82.07 ms | **met**: Wax takes 83% of its time |
| D155. Faster than Python's built-ins | `HugeDecimal`: 2,000 years of exact 5% interest, 4,048 digits | 403.34 µs | 904.90 µs | **met**: Wax takes 45% of its time |
| D155. Faster than Python's built-ins | `HugeDecimal`: the money sums, kept exactly | 79.48 ms | 166.18 ms | **met**: Wax takes 48% of its time |
| 2. Faster than V8 `--jitless` | `fib(32)`, recursive | 31.30 ms | 98.15 ms | **met**: Wax takes 32% of its time |
| 2. Faster than V8 `--jitless` | n-body, 100,000 steps | 53.11 ms | 178.22 ms | **met**: Wax takes 30% of its time |
| 2. Within twice V8 `--jitless` | word count, 500,000 words | 24.56 ms | 53.29 ms | **met**: Wax takes 46% of its time |
| 2. Within twice V8 `--jitless` | text building, 20,000 joins | 331.73 µs | 515.16 µs | **met**: Wax takes 64% of its time |
| 6. Pausing costs about as much as a call | patrolling scripts | resume 21 ns | host call 38 ns | **met** |
| 5. Thousands of scripts, each costing kilobytes | patrolling scripts | 512 B each, counted | | **met** |

Goal 3, full V8 with its JITs, has no target, nor has LuaJIT with its JIT (D142): their rows are in every table for reference. Loading a script from a text of its own is judged against Luau's interpreter alone, with LuaJIT's shown beside it (D150). Goal 7 holds for every number here: every check was on, except in the table that measures what the checks cost.

## Java's interpreter, for reference, Normal against Normal

HotSpot's bytecode interpreter alone (`java -Xint`), each program compiled by `javac` before it runs, with Luau's interpreter beside it. No goal is set against Java; these are measured only.

| Benchmark | Wax | Java `-Xint` | Luau (interpreter) | Wax's share of Java's time |
|---|---|---|---|---|
| `fib(32)`, recursive | 31.30 ms | 89.72 ms | 72.02 ms | 35% |
| n-body, 100,000 steps | 53.11 ms | 61.08 ms | 71.15 ms | 87% |
| spectral-norm, size 200 | 18.83 ms | 26.79 ms | 27.30 ms | 70% |
| fannkuch-redux, 9 | 99.14 ms | 124.04 ms | 215.46 ms | 80% |
| word count, 500,000 words | 24.56 ms | 808.52 ms | 29.76 ms | 3.0% |
| text building, 20,000 joins | 331.73 µs | 113.55 ms | 167.33 ms | 0.3% |
| binary-trees, depth 14 | 105.88 ms | 158.20 ms | 143.72 ms | 67% |

## `fib(32)`, recursive

Tests: calls. Purpose isolates calls alone: a procedure calling itself 1,000 deep, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 85.17 ms | 240.04 µs | 84.81 ms | 101.73 ms | 3.2 MB | 372 B | 899.25 µs cold, 417 ns warm; 2.74 ms as a whole process | 32.0 KB counted by Wax; 176 B compiled |
| Luau (interpreter) | Purpose | 197.61 ms | 240.77 µs | 197.23 ms | 197.86 ms | 4.8 MB | 339 B | 5.26 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 93.24 ms | 5.43 ms | 90.21 ms | 89.77 ms | 1.9 MB | 339 B | 2.61 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 44.33 ms | 115.37 µs | 44.12 ms | 46.12 ms | 2.3 MB | 339 B | 2.50 ms as a whole process |  |
| Node `--jitless` | Purpose | 321.94 ms | 810.18 µs | 320.14 ms | 322.48 ms | 43.6 MB | 362 B | 18.47 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 120.96 ms | 834.65 µs | 120.20 ms | 124.88 ms | 49.5 MB | 362 B | 18.65 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 121.52 ms | 1.05 ms | 120.38 ms | 121.87 ms | 49.2 MB | 362 B | 19.68 ms as a whole process |  |
| Java `-Xint` | Purpose | 225.43 ms | 17.16 ms | 209.72 ms | 216.62 ms | 38.7 MB | 373 B | 17.76 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 44.42 ms | 2.31 ms | 42.74 ms | 44.55 ms | 42.1 MB | 373 B | 18.13 ms as a whole process |  |
| Wax | Normal | 31.30 ms | 245.12 µs | 30.82 ms | 33.10 ms | 3.0 MB | 161 B | 107.58 µs cold, 250 ns warm; 2.68 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled |
| Luau (interpreter) | Normal | 72.02 ms | 778.49 µs | 70.66 ms | 72.00 ms | 4.8 MB | 143 B | 5.23 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 35.08 ms | 1.75 ms | 33.79 ms | 33.97 ms | 1.9 MB | 143 B | 2.42 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 7.94 ms | 64.41 µs | 7.86 ms | 8.23 ms | 2.2 MB | 143 B | 2.50 ms as a whole process |  |
| Node `--jitless` | Normal | 98.15 ms | 12.08 ms | 92.93 ms | 96.86 ms | 43.4 MB | 137 B | 19.03 ms as a whole process |  |
| Node (JIT), from cold | Normal | 10.03 ms | 549.12 µs | 9.34 ms | 11.73 ms | 48.7 MB | 137 B | 19.05 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 10.06 ms | 685.31 µs | 9.41 ms | 11.52 ms | 48.6 MB | 137 B | 20.57 ms as a whole process |  |
| Java `-Xint` | Normal | 89.72 ms | 2.74 ms | 86.84 ms | 90.12 ms | 38.4 MB | 153 B | 17.80 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 2.97 ms | 64.77 µs | 2.91 ms | 3.62 ms | 42.0 MB | 153 B | 17.76 ms as a whole process |  |
| Wax | Ceil.source | 32.17 ms | 2.10 ms | 29.87 ms | 29.79 ms | 3.0 MB | 161 B | 95.25 µs cold, 209 ns warm; 3.33 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 31.87 ms | 2.84 ms | 28.74 ms | 39.55 ms | 3.0 MB | 161 B | 1.13 ms cold, 666 ns warm; 2.76 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.program | 30.02 ms | 293.06 µs | 29.71 ms | 51.45 ms | 2.6 MB | 161 B | 821.75 µs cold, 542 ns warm; 2.67 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 30.44 ms | 2.11 ms | 28.82 ms | 48.93 ms | 2.7 MB | 161 B | 987.08 µs cold, 667 ns warm; 2.85 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 73.13 ms | 1.77 ms | 71.39 ms | 74.72 ms | 4.9 MB | 143 B | 5.11 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 33.90 ms | 82.96 µs | 33.77 ms | 33.88 ms | 1.9 MB | 143 B | 2.37 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 7.22 ms | 76.39 µs | 7.13 ms | 7.32 ms | 2.2 MB | 143 B | 2.36 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 95.62 ms | 447.14 µs | 95.09 ms | 95.03 ms | 43.5 MB | 137 B | 18.99 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 9.69 ms | 274.00 µs | 9.50 ms | 10.30 ms | 48.7 MB | 137 B | 19.12 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 10.19 ms | 832.26 µs | 9.40 ms | 10.54 ms | 48.8 MB | 137 B | 21.50 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 90.50 ms | 1.92 ms | 88.58 ms | 90.41 ms | 38.5 MB | 153 B | 17.33 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 2.97 ms | 71.39 µs | 2.89 ms | 3.26 ms | 41.9 MB | 153 B | 18.31 ms as a whole process | the Normal program stands in |

## n-body, 100,000 steps

Tests: float maths, records. Purpose isolates float maths on one record's fields, 5,000,000 times, with nothing called or allocated.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 50.16 ms | 1.30 ms | 48.11 ms | 51.49 ms | 3.1 MB | 533 B | 129.33 µs cold, 250 ns warm; 2.81 ms as a whole process | 512 B counted by Wax; 232 B compiled |
| Luau (interpreter) | Purpose | 92.33 ms | 531.68 µs | 91.68 ms | 93.59 ms | 4.8 MB | 433 B | 5.37 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 77.51 ms | 357.61 µs | 77.13 ms | 76.43 ms | 1.9 MB | 433 B | 2.58 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 6.81 ms | 36.60 µs | 6.76 ms | 6.88 ms | 2.1 MB | 433 B | 2.51 ms as a whole process |  |
| Node `--jitless` | Purpose | 256.17 ms | 13.99 ms | 246.08 ms | 251.51 ms | 46.6 MB | 460 B | 20.33 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 19.91 ms | 790.08 µs | 18.03 ms | 20.56 ms | 51.2 MB | 460 B | 21.03 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 18.93 ms | 123.35 µs | 18.73 ms | 19.78 ms | 50.5 MB | 460 B | 18.90 ms as a whole process |  |
| Java `-Xint` | Purpose | 97.00 ms | 820.54 µs | 96.19 ms | 96.66 ms | 38.5 MB | 522 B | 17.55 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 6.53 ms | 304.37 µs | 6.33 ms | 17.50 ms | 41.9 MB | 522 B | 19.26 ms as a whole process |  |
| Wax | Normal | 53.11 ms | 608.55 µs | 52.43 ms | 55.02 ms | 3.6 MB | 3.5 KB | 314.12 µs cold, 292 ns warm; 2.97 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Luau (interpreter) | Normal | 71.15 ms | 1.90 ms | 69.83 ms | 70.67 ms | 4.8 MB | 3.0 KB | 5.47 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 72.23 ms | 824.31 µs | 71.64 ms | 79.76 ms | 1.9 MB | 3.0 KB | 2.56 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 5.24 ms | 35.10 µs | 5.19 ms | 5.41 ms | 2.2 MB | 3.0 KB | 2.50 ms as a whole process |  |
| Node `--jitless` | Normal | 178.22 ms | 6.66 ms | 171.07 ms | 183.16 ms | 48.2 MB | 3.1 KB | 18.63 ms as a whole process |  |
| Node (JIT), from cold | Normal | 3.89 ms | 21.32 µs | 3.85 ms | 6.47 ms | 52.3 MB | 3.1 KB | 19.15 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 3.89 ms | 27.90 µs | 3.85 ms | 5.64 ms | 52.2 MB | 3.1 KB | 20.06 ms as a whole process |  |
| Java `-Xint` | Normal | 61.08 ms | 159.65 µs | 60.87 ms | 64.48 ms | 38.5 MB | 3.4 KB | 17.47 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 3.51 ms | 54.93 µs | 3.46 ms | 8.95 ms | 43.6 MB | 3.4 KB | 17.78 ms as a whole process |  |
| Wax | Ceil.source | 47.84 ms | 653.30 µs | 46.87 ms | 49.19 ms | 3.5 MB | 3.5 KB | 281.92 µs cold, 333 ns warm; 2.93 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.machine | 48.32 ms | 374.29 µs | 47.58 ms | 49.75 ms | 3.6 MB | 3.5 KB | 2.92 ms cold, 500 ns warm; 3.03 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.program | 42.71 ms | 132.27 µs | 42.47 ms | 43.60 ms | 3.2 MB | 3.5 KB | 2.42 ms cold, 750 ns warm; 2.76 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.machine.program | 42.08 ms | 96.20 µs | 41.91 ms | 42.35 ms | 3.2 MB | 3.5 KB | 2.32 ms cold, 292 ns warm; 2.82 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Luau (interpreter) | Ceil.source | 69.83 ms | 219.91 µs | 69.33 ms | 70.14 ms | 4.8 MB | 3.0 KB | 5.45 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 72.49 ms | 983.10 µs | 71.59 ms | 72.39 ms | 1.9 MB | 3.0 KB | 2.64 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 5.29 ms | 52.62 µs | 5.22 ms | 5.56 ms | 2.2 MB | 3.0 KB | 2.54 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 178.62 ms | 6.03 ms | 171.88 ms | 182.32 ms | 48.2 MB | 3.1 KB | 19.03 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 3.91 ms | 41.81 µs | 3.86 ms | 5.74 ms | 51.9 MB | 3.1 KB | 18.90 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 3.88 ms | 31.32 µs | 3.85 ms | 5.77 ms | 52.2 MB | 3.1 KB | 19.92 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 61.53 ms | 537.29 µs | 60.85 ms | 66.41 ms | 38.5 MB | 3.4 KB | 18.15 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 3.50 ms | 73.12 µs | 3.43 ms | 5.51 ms | 43.7 MB | 3.4 KB | 18.83 ms as a whole process | the Normal program stands in |

## spectral-norm, size 200

Tests: loops, arrays, floats. Purpose isolates a loop over a list of 1,000 floats, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 13.84 ms | 84.16 µs | 13.70 ms | 13.82 ms | 3.2 MB | 394 B | 122.83 µs cold, 167 ns warm; 2.65 ms as a whole process | 8.5 KB counted by Wax; 216 B compiled |
| Luau (interpreter) | Purpose | 45.40 ms | 379.90 µs | 44.93 ms | 45.03 ms | 4.8 MB | 366 B | 4.93 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 77.57 ms | 207.66 µs | 77.29 ms | 77.01 ms | 2.0 MB | 366 B | 2.52 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 23.03 ms | 185.48 µs | 22.76 ms | 23.18 ms | 2.2 MB | 366 B | 2.53 ms as a whole process |  |
| Node `--jitless` | Purpose | 368.77 ms | 4.95 ms | 363.48 ms | 381.21 ms | 48.8 MB | 398 B | 19.16 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 34.91 ms | 38.26 ms | 15.90 ms | 22.25 ms | 52.7 MB | 398 B | 19.12 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 14.76 ms | 381.76 µs | 14.38 ms | 19.59 ms | 55.4 MB | 398 B | 19.73 ms as a whole process |  |
| Java `-Xint` | Purpose | 75.58 ms | 575.53 µs | 74.75 ms | 75.68 ms | 38.6 MB | 426 B | 17.52 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 9.79 ms | 112.16 µs | 9.59 ms | 12.38 ms | 42.4 MB | 426 B | 17.97 ms as a whole process |  |
| Wax | Normal | 18.83 ms | 247.06 µs | 18.36 ms | 18.50 ms | 3.3 MB | 1.2 KB | 170.42 µs cold, 334 ns warm; 2.83 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled |
| Luau (interpreter) | Normal | 27.30 ms | 363.41 µs | 26.81 ms | 27.50 ms | 4.8 MB | 981 B | 5.13 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 46.72 ms | 360.76 µs | 46.13 ms | 46.79 ms | 2.0 MB | 981 B | 2.58 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 1.53 ms | 23.43 µs | 1.50 ms | 1.74 ms | 2.3 MB | 981 B | 2.54 ms as a whole process |  |
| Node `--jitless` | Normal | 64.76 ms | 1.12 ms | 63.94 ms | 65.87 ms | 48.6 MB | 1.0 KB | 19.19 ms as a whole process |  |
| Node (JIT), from cold | Normal | 1.55 ms | 169.51 µs | 1.41 ms | 3.24 ms | 52.9 MB | 1.0 KB | 19.01 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 1.65 ms | 15.91 µs | 1.62 ms | 3.61 ms | 52.9 MB | 1.0 KB | 19.36 ms as a whole process |  |
| Java `-Xint` | Normal | 26.79 ms | 472.90 µs | 26.50 ms | 26.84 ms | 39.2 MB | 1.1 KB | 17.82 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 685.58 µs | 48.82 µs | 660.08 µs | 4.50 ms | 44.6 MB | 1.1 KB | 18.35 ms as a whole process |  |
| Wax | Ceil.source | 18.93 ms | 123.56 µs | 18.71 ms | 18.77 ms | 3.4 MB | 1.2 KB | 181.62 µs cold, 292 ns warm; 2.83 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 20.06 ms | 485.02 µs | 19.31 ms | 19.49 ms | 3.3 MB | 1.2 KB | 165.50 µs cold, 292 ns warm; 2.72 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.program | 20.17 ms | 86.03 µs | 20.04 ms | 20.48 ms | 3.0 MB | 1.2 KB | 144.42 µs cold, 250 ns warm; 2.75 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 19.06 ms | 90.49 µs | 18.96 ms | 19.36 ms | 3.0 MB | 1.2 KB | 139.33 µs cold, 125 ns warm; 2.71 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 27.34 ms | 507.83 µs | 26.51 ms | 27.76 ms | 4.8 MB | 981 B | 5.22 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 45.48 ms | 635.77 µs | 44.44 ms | 44.83 ms | 2.0 MB | 981 B | 2.78 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.57 ms | 35.97 µs | 1.53 ms | 1.75 ms | 2.3 MB | 981 B | 2.71 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 66.79 ms | 1.81 ms | 64.48 ms | 64.98 ms | 48.6 MB | 1.0 KB | 21.11 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 1.66 ms | 178.26 µs | 1.46 ms | 3.45 ms | 52.8 MB | 1.0 KB | 21.29 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 1.67 ms | 51.12 µs | 1.62 ms | 3.94 ms | 53.0 MB | 1.0 KB | 21.49 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 28.03 ms | 166.36 µs | 27.69 ms | 28.18 ms | 39.4 MB | 1.1 KB | 21.22 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 729.63 µs | 79.31 µs | 665.54 µs | 5.11 ms | 45.0 MB | 1.1 KB | 18.37 ms as a whole process | the Normal program stands in |

## fannkuch-redux, 9

Tests: array shuffling, `Int` maths. Purpose isolates reversing a list of 16 integers in place, 1,000,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 79.40 ms | 179.15 µs | 79.15 ms | 79.00 ms | 3.1 MB | 594 B | 122.83 µs cold, 292 ns warm; 2.79 ms as a whole process | 688 B counted by Wax; 280 B compiled |
| Luau (interpreter) | Purpose | 88.75 ms | 1.43 ms | 86.53 ms | 90.54 ms | 4.9 MB | 518 B | 5.07 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 52.78 ms | 469.59 µs | 51.80 ms | 52.51 ms | 1.9 MB | 518 B | 2.36 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 6.13 ms | 20.98 µs | 6.08 ms | 6.20 ms | 2.2 MB | 518 B | 2.31 ms as a whole process |  |
| Node `--jitless` | Purpose | 146.88 ms | 1.99 ms | 144.50 ms | 149.64 ms | 43.5 MB | 563 B | 18.57 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 3.66 ms | 41.38 µs | 3.61 ms | 5.31 ms | 49.5 MB | 563 B | 18.95 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 3.64 ms | 36.96 µs | 3.60 ms | 4.54 ms | 49.5 MB | 563 B | 18.21 ms as a whole process |  |
| Java `-Xint` | Purpose | 87.35 ms | 942.32 µs | 85.35 ms | 85.81 ms | 38.5 MB | 573 B | 16.98 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 3.54 ms | 54.32 µs | 3.49 ms | 5.78 ms | 42.0 MB | 573 B | 17.86 ms as a whole process |  |
| Wax | Normal | 99.14 ms | 648.85 µs | 98.46 ms | 99.71 ms | 3.3 MB | 1.8 KB | 191.12 µs cold, 375 ns warm; 2.66 ms as a whole process | 984 B counted by Wax; 664 B compiled |
| Luau (interpreter) | Normal | 215.46 ms | 2.26 ms | 209.13 ms | 222.46 ms | 4.8 MB | 1.7 KB | 5.05 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 145.86 ms | 211.86 µs | 145.54 ms | 144.05 ms | 2.0 MB | 1.7 KB | 2.49 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 49.30 ms | 343.82 µs | 48.60 ms | 49.62 ms | 2.3 MB | 1.7 KB | 2.38 ms as a whole process |  |
| Node `--jitless` | Normal | 155.85 ms | 789.23 µs | 155.12 ms | 156.61 ms | 45.6 MB | 1.7 KB | 18.93 ms as a whole process |  |
| Node (JIT), from cold | Normal | 14.07 ms | 132.41 µs | 13.89 ms | 15.45 ms | 52.2 MB | 1.7 KB | 18.83 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 13.86 ms | 84.27 µs | 13.75 ms | 15.68 ms | 52.3 MB | 1.7 KB | 18.74 ms as a whole process |  |
| Java `-Xint` | Normal | 124.04 ms | 370.31 µs | 123.77 ms | 125.52 ms | 51.2 MB | 1.7 KB | 17.13 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 12.50 ms | 179.01 µs | 12.18 ms | 18.65 ms | 75.0 MB | 1.7 KB | 17.03 ms as a whole process |  |
| Wax | Ceil.source | 98.15 ms | 320.18 µs | 97.49 ms | 99.65 ms | 3.3 MB | 1.8 KB | 173.71 µs cold, 250 ns warm; 2.75 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 98.53 ms | 157.86 µs | 98.22 ms | 99.26 ms | 3.3 MB | 1.8 KB | 163.67 µs cold, 250 ns warm; 2.52 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.program | 103.85 ms | 896.36 µs | 103.09 ms | 103.68 ms | 3.0 MB | 1.8 KB | 461.00 µs cold, 291 ns warm; 2.66 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 106.58 ms | 911.38 µs | 105.49 ms | 107.61 ms | 3.0 MB | 1.8 KB | 145.04 µs cold, 250 ns warm; 2.84 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 211.90 ms | 3.92 ms | 208.25 ms | 213.82 ms | 4.8 MB | 1.7 KB | 5.58 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 148.15 ms | 1.54 ms | 146.69 ms | 157.54 ms | 2.0 MB | 1.7 KB | 2.64 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 48.97 ms | 532.36 µs | 48.09 ms | 49.09 ms | 2.3 MB | 1.7 KB | 2.60 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 159.83 ms | 4.84 ms | 156.45 ms | 157.58 ms | 45.5 MB | 1.7 KB | 18.15 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 14.02 ms | 94.20 µs | 13.89 ms | 15.62 ms | 52.2 MB | 1.7 KB | 18.51 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 14.18 ms | 192.87 µs | 14.00 ms | 15.53 ms | 52.2 MB | 1.7 KB | 18.64 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 125.72 ms | 1.21 ms | 123.78 ms | 127.95 ms | 51.2 MB | 1.7 KB | 17.33 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 12.85 ms | 474.77 µs | 12.54 ms | 19.72 ms | 84.9 MB | 1.7 KB | 18.14 ms as a whole process | the Normal program stands in |

## word count, 500,000 words

Tests: `Dict` and `Text`. Purpose isolates looking up and counting 1,000 text keys in a `Dict`, 5,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 59.74 ms | 3.59 ms | 56.76 ms | 58.28 ms | 3.7 MB | 527 B | 124.17 µs cold, 334 ns warm; 2.68 ms as a whole process | 162.0 KB counted by Wax; 328 B compiled |
| Luau (interpreter) | Purpose | 63.67 ms | 519.55 µs | 62.95 ms | 63.67 ms | 4.8 MB | 540 B | 5.31 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 30.52 ms | 1.47 ms | 28.62 ms | 33.67 ms | 2.2 MB | 540 B | 2.67 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 4.73 ms | 38.89 µs | 4.65 ms | 4.81 ms | 2.4 MB | 540 B | 2.56 ms as a whole process |  |
| Node `--jitless` | Purpose | 242.44 ms | 16.65 ms | 234.58 ms | 240.26 ms | 48.8 MB | 514 B | 18.63 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 81.97 ms | 21.44 ms | 64.79 ms | 91.80 ms | 52.6 MB | 514 B | 19.35 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 71.08 ms | 3.06 ms | 69.36 ms | 94.09 ms | 52.8 MB | 514 B | 19.75 ms as a whole process |  |
| Java `-Xint` | Purpose | 1927.64 ms | 37.00 ms | 1891.64 ms | 2017.99 ms | 51.3 MB | 588 B | 16.79 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 35.24 ms | 569.40 µs | 34.28 ms | 62.10 ms | 156.7 MB | 588 B | 17.12 ms as a whole process |  |
| Wax | Normal | 24.56 ms | 105.62 µs | 24.35 ms | 24.62 ms | 4.4 MB | 547 B | 126.62 µs cold, 333 ns warm; 2.64 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled |
| Luau (interpreter) | Normal | 29.76 ms | 157.69 µs | 29.46 ms | 29.70 ms | 6.0 MB | 478 B | 5.03 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 31.45 ms | 539.58 µs | 30.38 ms | 31.24 ms | 3.0 MB | 478 B | 2.46 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 12.41 ms | 694.85 µs | 11.46 ms | 13.07 ms | 3.4 MB | 478 B | 2.50 ms as a whole process |  |
| Node `--jitless` | Normal | 53.29 ms | 2.33 ms | 51.65 ms | 52.21 ms | 56.7 MB | 477 B | 18.98 ms as a whole process |  |
| Node (JIT), from cold | Normal | 34.76 ms | 378.11 µs | 34.44 ms | 35.99 ms | 62.6 MB | 477 B | 18.19 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 34.97 ms | 566.95 µs | 34.29 ms | 35.39 ms | 88.2 MB | 477 B | 19.48 ms as a whole process |  |
| Java `-Xint` | Normal | 808.52 ms | 7.90 ms | 796.81 ms | 812.59 ms | 54.2 MB | 527 B | 16.41 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 14.73 ms | 167.97 µs | 14.51 ms | 31.81 ms | 159.5 MB | 527 B | 16.98 ms as a whole process |  |
| Wax | Ceil.source | 24.56 ms | 55.44 µs | 24.46 ms | 24.65 ms | 4.4 MB | 547 B | 121.58 µs cold, 417 ns warm; 2.69 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 26.66 ms | 7.12 ms | 24.34 ms | 24.46 ms | 4.4 MB | 547 B | 2.76 ms cold, 833 ns warm; 2.88 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.program | 22.65 ms | 244.50 µs | 22.04 ms | 22.95 ms | 4.2 MB | 547 B | 2.08 ms cold, 500 ns warm; 2.63 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 20.69 ms | 305.90 µs | 20.46 ms | 21.49 ms | 4.2 MB | 547 B | 2.18 ms cold, 292 ns warm; 2.52 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 29.88 ms | 88.65 µs | 29.78 ms | 29.73 ms | 6.0 MB | 478 B | 5.00 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 31.42 ms | 241.71 µs | 31.03 ms | 30.21 ms | 3.0 MB | 478 B | 2.54 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 12.36 ms | 655.20 µs | 11.51 ms | 12.64 ms | 3.4 MB | 478 B | 2.46 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 51.57 ms | 2.37 ms | 50.23 ms | 51.98 ms | 56.7 MB | 477 B | 18.84 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 34.72 ms | 193.78 µs | 34.48 ms | 35.78 ms | 62.7 MB | 477 B | 18.61 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 34.63 ms | 352.95 µs | 34.24 ms | 35.19 ms | 88.3 MB | 477 B | 19.70 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 813.20 ms | 8.48 ms | 797.72 ms | 808.37 ms | 54.2 MB | 527 B | 19.76 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 14.68 ms | 147.70 µs | 14.52 ms | 31.67 ms | 159.1 MB | 527 B | 19.42 ms as a whole process | the Normal program stands in |

## text building, 20,000 joins

Tests: joining text many times. Purpose isolates one text growing by two characters, 30,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 300.92 µs | 8.27 µs | 292.00 µs | 325.04 µs | 3.4 MB | 216 B | 92.83 µs cold, 375 ns warm; 2.92 ms as a whole process | 64.6 KB counted by Wax; 96 B compiled |
| Luau (interpreter) | Purpose | 145.15 ms | 1.46 ms | 142.96 ms | 147.23 ms | 11.0 MB | 195 B | 6.94 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 34.48 ms | 4.27 ms | 32.71 ms | 35.70 ms | 3.6 MB | 195 B | 2.57 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 21.03 ms | 256.23 µs | 20.75 ms | 21.79 ms | 3.8 MB | 195 B | 2.44 ms as a whole process |  |
| Node `--jitless` | Purpose | 385.01 µs | 140.30 µs | 265.92 µs | 1.06 ms | 52.8 MB | 223 B | 20.62 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 227.76 µs | 162.18 µs | 93.92 µs | 1.41 ms | 57.9 MB | 223 B | 19.16 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 170.01 µs | 167.58 µs | 55.83 µs | 914.92 µs | 58.7 MB | 223 B | 19.25 ms as a whole process |  |
| Java `-Xint` | Purpose | 102.47 ms | 2.28 ms | 101.16 ms | 134.10 ms | 399.0 MB | 234 B | 17.66 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 26.50 ms | 291.68 µs | 26.21 ms | 55.61 ms | 1 GB | 234 B | 18.38 ms as a whole process |  |
| Wax | Normal | 331.73 µs | 4.27 µs | 326.83 µs | 354.88 µs | 3.5 MB | 186 B | 99.12 µs cold, 375 ns warm; 2.56 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled |
| Luau (interpreter) | Normal | 167.33 ms | 2.58 ms | 163.28 ms | 173.71 ms | 12.1 MB | 138 B | 5.17 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 42.28 ms | 401.27 µs | 41.37 ms | 41.54 ms | 4.9 MB | 138 B | 2.52 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 19.28 ms | 126.83 µs | 19.04 ms | 19.89 ms | 5.3 MB | 138 B | 2.53 ms as a whole process |  |
| Node `--jitless` | Normal | 515.16 µs | 340.41 µs | 270.58 µs | 1.14 ms | 61.5 MB | 155 B | 18.68 ms as a whole process |  |
| Node (JIT), from cold | Normal | 500.52 µs | 476.44 µs | 138.75 µs | 1.08 ms | 65.4 MB | 155 B | 18.41 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 284.33 µs | 334.25 µs | 125.33 µs | 1.07 ms | 69.5 MB | 155 B | 18.57 ms as a whole process |  |
| Java `-Xint` | Normal | 113.55 ms | 644.71 µs | 113.13 ms | 138.17 ms | 399.2 MB | 169 B | 17.09 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 32.11 ms | 248.27 µs | 31.82 ms | 59.53 ms | 1 GB | 169 B | 17.24 ms as a whole process |  |
| Wax | Ceil.source | 329.39 µs | 3.32 µs | 327.08 µs | 361.38 µs | 3.5 MB | 186 B | 102.17 µs cold, 375 ns warm; 2.61 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 342.28 µs | 2.44 µs | 339.50 µs | 372.33 µs | 3.5 MB | 186 B | 2.65 ms cold, 667 ns warm; 2.53 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.program | 282.04 µs | 2.23 µs | 278.50 µs | 659.67 µs | 3.2 MB | 186 B | 2.04 ms cold, 542 ns warm; 2.40 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 280.80 µs | 1.54 µs | 279.25 µs | 492.25 µs | 3.2 MB | 186 B | 1.93 ms cold, 250 ns warm; 2.54 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 160.90 ms | 2.24 ms | 159.85 ms | 162.29 ms | 12.9 MB | 138 B | 4.86 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 41.38 ms | 470.63 µs | 40.87 ms | 41.55 ms | 5.1 MB | 138 B | 2.39 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 19.09 ms | 146.04 µs | 18.89 ms | 20.14 ms | 5.4 MB | 138 B | 2.51 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 520.34 µs | 339.49 µs | 275.79 µs | 1.13 ms | 61.6 MB | 155 B | 18.15 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 495.30 µs | 484.01 µs | 126.21 µs | 1.05 ms | 65.3 MB | 155 B | 18.03 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 284.04 µs | 339.05 µs | 125.67 µs | 1.03 ms | 69.5 MB | 155 B | 18.58 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 10.93 ms | 161.06 µs | 10.78 ms | 10.96 ms | 42.6 MB | 322 B | 16.50 ms as a whole process |  |
| Java (JIT), warmed up | Ceil.source | 113.02 µs | 72.21 µs | 80.50 µs | 1.47 ms | 53.7 MB | 322 B | 17.08 ms as a whole process |  |

## binary-trees, depth 14

Tests: making and dropping heap values (joined by D72). Purpose isolates making and dropping a tree 10 deep, 2,000 times, never reading it.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 78.56 ms | 803.21 µs | 77.15 ms | 80.52 ms | 3.3 MB | 519 B | 122.58 µs cold, 292 ns warm; 2.70 ms as a whole process | 65.9 KB counted by Wax; 216 B compiled |
| Luau (interpreter) | Purpose | 93.60 ms | 1.01 ms | 92.50 ms | 93.19 ms | 4.8 MB | 411 B | 5.01 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 120.38 ms | 3.05 ms | 117.33 ms | 117.94 ms | 2.6 MB | 411 B | 2.50 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 92.54 ms | 567.44 µs | 91.54 ms | 93.35 ms | 2.9 MB | 411 B | 2.48 ms as a whole process |  |
| Node `--jitless` | Purpose | 75.22 ms | 287.83 µs | 74.91 ms | 79.25 ms | 59.8 MB | 444 B | 18.55 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 10.39 ms | 277.01 µs | 10.11 ms | 12.94 ms | 65.9 MB | 444 B | 18.60 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 10.35 ms | 642.93 µs | 9.95 ms | 13.06 ms | 115.0 MB | 444 B | 18.66 ms as a whole process |  |
| Java `-Xint` | Purpose | 150.30 ms | 4.07 ms | 147.29 ms | 150.55 ms | 70.1 MB | 595 B | 16.60 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 10.07 ms | 168.70 µs | 9.93 ms | 15.19 ms | 401.9 MB | 595 B | 18.20 ms as a whole process |  |
| Wax | Normal | 105.88 ms | 3.54 ms | 102.03 ms | 104.83 ms | 7.9 MB | 966 B | 151.04 µs cold, 250 ns warm; 2.56 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled |
| Luau (interpreter) | Normal | 143.72 ms | 11.52 ms | 134.81 ms | 132.75 ms | 41.5 MB | 799 B | 5.23 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 128.36 ms | 1.04 ms | 126.42 ms | 128.41 ms | 42.0 MB | 799 B | 2.60 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 82.00 ms | 818.56 µs | 81.36 ms | 81.64 ms | 43.4 MB | 799 B | 2.60 ms as a whole process |  |
| Node `--jitless` | Normal | 114.21 ms | 2.60 ms | 111.78 ms | 118.44 ms | 213.6 MB | 878 B | 18.80 ms as a whole process |  |
| Node (JIT), from cold | Normal | 14.25 ms | 977.76 µs | 13.36 ms | 17.50 ms | 129.9 MB | 878 B | 19.41 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 13.40 ms | 56.77 µs | 13.34 ms | 17.11 ms | 224.3 MB | 878 B | 18.77 ms as a whole process |  |
| Java `-Xint` | Normal | 158.20 ms | 1.48 ms | 156.60 ms | 164.20 ms | 86.9 MB | 1.0 KB | 17.24 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 9.71 ms | 266.28 µs | 9.47 ms | 17.30 ms | 518.3 MB | 1.0 KB | 17.75 ms as a whole process |  |
| Wax | Ceil.source | 103.81 ms | 815.95 µs | 102.43 ms | 104.62 ms | 7.9 MB | 966 B | 146.42 µs cold, 250 ns warm; 2.93 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 98.18 ms | 838.79 µs | 97.03 ms | 100.29 ms | 7.9 MB | 966 B | 416.29 µs cold, 291 ns warm; 2.67 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.program | 99.83 ms | 628.50 µs | 98.63 ms | 101.06 ms | 7.6 MB | 966 B | 2.90 ms cold, 167 ns warm; 2.77 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 103.42 ms | 1.34 ms | 101.60 ms | 105.46 ms | 7.7 MB | 966 B | 539.21 µs cold, 167 ns warm; 2.96 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 146.33 ms | 8.38 ms | 136.96 ms | 142.78 ms | 40.8 MB | 799 B | 5.52 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 131.88 ms | 1.69 ms | 128.48 ms | 139.11 ms | 39.9 MB | 799 B | 2.55 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 83.54 ms | 1.64 ms | 81.50 ms | 85.62 ms | 39.5 MB | 799 B | 2.50 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 112.24 ms | 2.41 ms | 110.17 ms | 115.97 ms | 213.4 MB | 878 B | 18.67 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 14.24 ms | 1.05 ms | 13.17 ms | 17.34 ms | 129.8 MB | 878 B | 17.88 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 13.45 ms | 306.41 µs | 13.26 ms | 16.87 ms | 224.4 MB | 878 B | 18.60 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 160.68 ms | 4.80 ms | 155.80 ms | 164.11 ms | 102.9 MB | 1.0 KB | 17.29 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 9.67 ms | 260.26 µs | 9.49 ms | 17.38 ms | 518.4 MB | 1.0 KB | 17.32 ms as a whole process | the Normal program stands in |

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
| Wax | Normal | 1069.60 ms | 1.21 ms | 1067.84 ms | 1048.11 ms | 7.3 MB | 5.8 KB | 361.21 µs cold, 500 ns warm; 2.79 ms as a whole process | 2.3 MB counted by Wax; 3.2 KB compiled |
| Luau (interpreter) | Normal | 1255.32 ms | 8.94 ms | 1249.65 ms | 1254.99 ms | 22.2 MB | 5.0 KB | 5.21 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 1486.61 ms | 37.88 ms | 1441.39 ms | 1459.88 ms | 14.3 MB | 5.0 KB | 2.64 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 582.50 ms | 18.90 ms | 552.53 ms | 567.66 ms | 18.8 MB | 5.0 KB | 2.55 ms as a whole process |  |

Wax takes 85% of Luau's interpreter's time here, for reference: D184 sets no goal.

## 1,000 patrolling scripts

Tests: loading, pausing, footprint. Each script is loaded from its own copy of the same text and paused in its patrol; then every one is resumed 100 times, and then a procedure of each is called 100 times. Purpose isolates pausing: one script, resumed 1000000 times. Each row is 10 whole processes. Loading is timed three ways: every script from a text of its own, so that nothing compiled is reused; every script from the same text, where Wax reuses what it compiled, and the other engines compile once and make each script from that; and every script from a compiled file of its own, a `.waxc` for Wax and `string.dump`'s bytecode, as `luajit -b` writes it, for LuaJIT (D171). Wax frees each script loaded from a text or a file of its own inside its timing, before loading the next.

| Engine | Kind | Load, each from its own text | Load, each from the same text | Load, each from a compiled file (D141) | Resume, each | Call, each | Memory, each script | Peak memory | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 100.01 µs (±20.79 µs, least 83.04 µs) | 28.56 µs (±9.41 µs, least 19.79 µs) | 13.76 µs (±7.62 µs, least 9.54 µs) | 21 ns (±0 ns, least 20 ns) | 39 ns (±1 ns, least 38 ns) | 512 B | 4.6 MB | counted by Wax |
| Luau (interpreter) | Purpose | 11.03 µs (±984 ns, least 9.04 µs) | 17.58 µs (±1.71 µs, least 15.58 µs) | ? | 41 ns (±2 ns, least 39 ns) | 21 ns (±1 ns, least 18 ns) | 3.0 KB | 4.8 MB | the engine's own heap |
| LuaJIT `-joff` | Purpose | 3.70 µs (±675 ns, least 3.00 µs) | 6.50 µs (±1.18 µs, least 5.00 µs) | 1.70 µs (±949 ns, least 1.00 µs) | 22 ns (±1 ns, least 19 ns) | 15 ns (±2 ns, least 12 ns) | 1.2 KB | 1.9 MB | the engine's own heap |
| LuaJIT (JIT) | Purpose | 3.70 µs (±483 ns, least 3.00 µs) | 7.00 µs (±2.16 µs, least 4.00 µs) | 1.20 µs (±632 ns, least 0 ns) | 13 ns (±0 ns, least 12 ns) | 0 ns (±0 ns, least 0 ns) | 1.2 KB | 2.2 MB | the engine's own heap |
| Node `--jitless` | Purpose | 33.75 µs (±6.12 µs, least 19.83 µs) | 78.32 µs (±126.42 µs, least 36.17 µs) | ? | 57 ns (±2 ns, least 54 ns) | 29 ns (±0 ns, least 29 ns) | 0 B | 45.9 MB | the engine's own heap |
| Node (JIT) | Purpose | 31.53 µs (±7.95 µs, least 19.38 µs) | 40.61 µs (±5.74 µs, least 35.92 µs) | ? | 8 ns (±1 ns, least 8 ns) | 2 ns (±0 ns, least 2 ns) | 0 B | 53.2 MB | the engine's own heap |
| Wax | Normal | 4.75 µs (±51 ns, least 4.69 µs) | 168 ns (±10 ns, least 160 ns) | 531 ns (±7 ns, least 523 ns) | 21 ns (±0 ns, least 21 ns) | 38 ns (±0 ns, least 38 ns) | 512 B | 10.1 MB | counted by Wax |
| Luau (interpreter) | Normal | 4.76 µs (±144 ns, least 4.62 µs) | 186 ns (±10 ns, least 172 ns) | ? | 33 ns (±1 ns, least 32 ns) | 18 ns (±1 ns, least 17 ns) | 2.0 KB | 6.3 MB | the engine's own heap |
| LuaJIT `-joff` | Normal | 1.78 µs (±12 ns, least 1.76 µs) | 178 ns (±6 ns, least 172 ns) | 281 ns (±5 ns, least 273 ns) | 27 ns (±0 ns, least 26 ns) | 14 ns (±1 ns, least 13 ns) | 1.0 KB | 5.2 MB | the engine's own heap |
| LuaJIT (JIT) | Normal | 1.78 µs (±11 ns, least 1.77 µs) | 351 ns (±6 ns, least 341 ns) | 401 ns (±134 ns, least 245 ns) | 92 ns (±2 ns, least 89 ns) | 112 ns (±16 ns, least 99 ns) | 1.0 KB | 6.1 MB | the engine's own heap |
| Node `--jitless` | Normal | 1.14 µs (±28 ns, least 1.10 µs) | 664 ns (±11 ns, least 648 ns) | ? | 49 ns (±1 ns, least 48 ns) | 24 ns (±1 ns, least 23 ns) | 643 B | 48.8 MB | the engine's own heap |
| Node (JIT) | Normal | 1.10 µs (±23 ns, least 1.06 µs) | 668 ns (±18 ns, least 633 ns) | ? | 22 ns (±0 ns, least 21 ns) | 6 ns (±1 ns, least 5 ns) | 643 B | 56.0 MB | the engine's own heap |
| Wax | Ceil.source | 4.75 µs (±59 ns, least 4.67 µs) | 156 ns (±11 ns, least 140 ns) | 531 ns (±8 ns, least 519 ns) | 21 ns (±0 ns, least 21 ns) | 38 ns (±0 ns, least 38 ns) | 512 B | 10.0 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.machine | 4.71 µs (±43 ns, least 4.65 µs) | 165 ns (±18 ns, least 142 ns) | 536 ns (±11 ns, least 527 ns) | 21 ns (±0 ns, least 21 ns) | 38 ns (±0 ns, least 38 ns) | 512 B | 9.9 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.program | 4.01 µs (±44 ns, least 3.96 µs) | 154 ns (±6 ns, least 144 ns) | 479 ns (±11 ns, least 453 ns) | 18 ns (±0 ns, least 17 ns) | 34 ns (±0 ns, least 34 ns) | 512 B | 9.6 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.machine.program | 4.01 µs (±19 ns, least 3.99 µs) | 148 ns (±5 ns, least 142 ns) | 461 ns (±12 ns, least 446 ns) | 18 ns (±0 ns, least 18 ns) | 34 ns (±0 ns, least 34 ns) | 512 B | 9.6 MB | counted by Wax; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 4.65 µs (±61 ns, least 4.56 µs) | 183 ns (±7 ns, least 174 ns) | ? | 33 ns (±1 ns, least 33 ns) | 17 ns (±0 ns, least 17 ns) | 2.0 KB | 6.3 MB | the engine's own heap; the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 1.77 µs (±17 ns, least 1.74 µs) | 179 ns (±7 ns, least 167 ns) | 280 ns (±8 ns, least 266 ns) | 27 ns (±0 ns, least 27 ns) | 17 ns (±3 ns, least 14 ns) | 1.0 KB | 5.2 MB | the engine's own heap; the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.79 µs (±20 ns, least 1.76 µs) | 349 ns (±11 ns, least 333 ns) | 430 ns (±125 ns, least 249 ns) | 93 ns (±4 ns, least 89 ns) | 109 ns (±15 ns, least 99 ns) | 1.0 KB | 6.1 MB | the engine's own heap; the Normal program stands in |
| Node `--jitless` | Ceil.source | 1.14 µs (±29 ns, least 1.11 µs) | 681 ns (±15 ns, least 653 ns) | ? | 51 ns (±1 ns, least 50 ns) | 23 ns (±1 ns, least 23 ns) | 643 B | 48.8 MB | the engine's own heap; the Normal program stands in |
| Node (JIT) | Ceil.source | 1.10 µs (±23 ns, least 1.06 µs) | 661 ns (±18 ns, least 627 ns) | ? | 22 ns (±1 ns, least 21 ns) | 6 ns (±1 ns, least 5 ns) | 643 B | 56.0 MB | the engine's own heap; the Normal program stands in |

## What Wax's checks cost (Purpose)

D58 asks for the cost of Wax's checks to be measured, not guessed. Each row runs a Normal program on a build of the VM with one kind of check left out. Those builds exist only for this table: a script never runs without its checks (D17).

| Benchmark | With every check | Without the-float-check |
|---|---|---|
| `fib(32)`, recursive | 30.75 ms | 30.89 ms (+0.5%) |
| n-body, 100,000 steps | 53.56 ms | 47.27 ms (-11.7%) |
| spectral-norm, size 200 | 19.05 ms | 16.58 ms (-13.0%) |
| fannkuch-redux, 9 | 98.59 ms | 97.75 ms (-0.9%) |
| word count, 500,000 words | 24.33 ms | 25.48 ms (+4.7%) |
| text building, 20,000 joins | 330.95 µs | 329.48 µs (-0.4%) |
| binary-trees, depth 14 | 102.58 ms | 101.67 ms (-0.9%) |

## The big number types, one operation at a time (Purpose)

The fixed set of the big-number speed job: each type's operations on numbers of each size, over and over, with the same programs in Wax (`bench/programs/bignum.TYPE.wax`), in Python (`bignum.TYPE.py`, with `int`, or `decimal` set to decimal128's rules for `Decimal` and with room for every digit for `HugeDecimal`) and, for `HugeInt`, in `gmpy2` for reference. Sizes are in digits; a `Decimal` holds 34 at most. Python is the bar; `gmpy2` has no target.

| Type | Operation | Digits | Wax mean | Wax least | Python mean | Python least | `gmpy2` mean | Wax's share of Python's time |
|---|---|---|---|---|---|---|---|---|
| `HugeInt` | adding | 18 | 85.33 ms | 84.53 ms | 45.99 ms | 45.37 ms | 59.16 ms | 186% |
| `HugeInt` | adding | 300 | 94.93 ms | 94.41 ms | 54.83 ms | 54.36 ms | 34.86 ms | 173% |
| `HugeInt` | adding | 3000 | 87.91 ms | 87.60 ms | 93.90 ms | 92.79 ms | 22.04 ms | 94% |
| `HugeInt` | multiplying | 18 | 89.01 ms | 87.88 ms | 82.90 ms | 82.68 ms | 77.38 ms | 107% |
| `HugeInt` | multiplying | 300 | 83.11 ms | 82.52 ms | 89.77 ms | 89.48 ms | 12.82 ms | 93% |
| `HugeInt` | multiplying | 3000 | 54.76 ms | 53.20 ms | 53.94 ms | 53.81 ms | 5.46 ms | 102% |
| `HugeInt` | dividing | 18 | 131.74 ms | 129.67 ms | 147.51 ms | 146.51 ms | 100.71 ms | 89% |
| `HugeInt` | dividing | 300 | 156.86 ms | 155.61 ms | 204.94 ms | 199.13 ms | 32.69 ms | 77% |
| `HugeInt` | dividing | 3000 | 128.68 ms | 127.31 ms | 132.07 ms | 130.52 ms | 12.57 ms | 97% |
| `HugeInt` | powers | 18 | 100.95 ms | 97.56 ms | 157.27 ms | 152.98 ms | 176.50 ms | 64% |
| `HugeInt` | powers | 300 | 39.38 ms | 38.71 ms | 38.82 ms | 38.68 ms | 13.29 ms | 101% |
| `HugeInt` | powers | 3000 | 21.43 ms | 21.34 ms | 16.65 ms | 16.58 ms | 2.34 ms | 129% |
| `HugeInt` | showing as text | 18 | 136.16 ms | 135.65 ms | 154.29 ms | 153.72 ms | 207.90 ms | 88% |
| `HugeInt` | showing as text | 300 | 138.80 ms | 138.07 ms | 115.65 ms | 115.25 ms | 69.27 ms | 120% |
| `HugeInt` | showing as text | 3000 | 80.44 ms | 80.12 ms | 133.10 ms | 126.97 ms | 15.67 ms | 60% |
| `Decimal` | adding | 6 | 63.63 ms | 62.53 ms | 64.16 ms | 63.29 ms | – | 99% |
| `Decimal` | adding | 34 | 63.50 ms | 62.52 ms | 68.11 ms | 66.64 ms | – | 93% |
| `Decimal` | multiplying | 6 | 30.67 ms | 30.39 ms | 35.88 ms | 33.94 ms | – | 85% |
| `Decimal` | multiplying | 34 | 53.70 ms | 52.78 ms | 48.64 ms | 47.88 ms | – | 110% |
| `Decimal` | dividing | 6 | 73.02 ms | 72.76 ms | 57.87 ms | 56.33 ms | – | 126% |
| `Decimal` | dividing | 34 | 85.23 ms | 84.91 ms | 114.80 ms | 113.63 ms | – | 74% |
| `Decimal` | powers | 6 | 77.86 ms | 77.67 ms | 103.42 ms | 103.14 ms | – | 75% |
| `Decimal` | powers | 34 | 195.29 ms | 193.77 ms | 187.15 ms | 182.67 ms | – | 104% |
| `Decimal` | showing as text | 6 | 38.03 ms | 37.69 ms | 43.48 ms | 41.03 ms | – | 87% |
| `Decimal` | showing as text | 34 | 66.93 ms | 66.30 ms | 69.97 ms | 69.12 ms | – | 96% |
| `HugeDecimal` | adding | 18 | 106.52 ms | 105.47 ms | 118.73 ms | 117.90 ms | – | 90% |
| `HugeDecimal` | adding | 300 | 107.21 ms | 106.56 ms | 99.16 ms | 94.63 ms | – | 108% |
| `HugeDecimal` | adding | 3000 | 90.88 ms | 90.59 ms | 69.05 ms | 68.65 ms | – | 132% |
| `HugeDecimal` | multiplying | 18 | 88.60 ms | 88.21 ms | 118.44 ms | 116.32 ms | – | 75% |
| `HugeDecimal` | multiplying | 300 | 83.73 ms | 83.44 ms | 98.35 ms | 98.18 ms | – | 85% |
| `HugeDecimal` | multiplying | 3000 | 52.57 ms | 52.23 ms | 150.09 ms | 147.31 ms | – | 35% |
| `HugeDecimal` | dividing | 18 | 291.27 ms | 280.07 ms | 365.22 ms | 348.35 ms | – | 80% |
| `HugeDecimal` | dividing | 300 | 201.12 ms | 196.67 ms | 1113.40 ms | 1097.37 ms | – | 18% |
| `HugeDecimal` | dividing | 3000 | 134.86 ms | 131.90 ms | 1195.23 ms | 1170.58 ms | – | 11% |
| `HugeDecimal` | powers | 18 | 104.09 ms | 102.29 ms | 352.72 ms | 346.46 ms | – | 30% |
| `HugeDecimal` | powers | 300 | 47.34 ms | 47.14 ms | 73.52 ms | 73.26 ms | – | 64% |
| `HugeDecimal` | powers | 3000 | 23.90 ms | 23.75 ms | 51.79 ms | 51.58 ms | – | 46% |
| `HugeDecimal` | showing as text | 18 | 204.24 ms | 203.77 ms | 205.58 ms | 204.77 ms | – | 99% |
| `HugeDecimal` | showing as text | 300 | 135.37 ms | 134.99 ms | 38.24 ms | 38.08 ms | – | 354% |
| `HugeDecimal` | showing as text | 3000 | 80.78 ms | 80.62 ms | 4.06 ms | 3.99 ms | – | 1990% |

## The big number types against Python (D155, D159), Normal

Python's built-ins are the bar: `int` for `HugeInt`, and `decimal` for `Decimal` (set to decimal128's rules) and `HugeDecimal` (with room for every digit, so it's exact). `gmpy2`, Python's binding to GMP, is shown for reference, with no target; it has no decimal type, so it runs the `HugeInt` programs only. The `Float` row shows what exactness costs.

| Program | Wax mean | Wax deviation | Wax least | Wax peak memory | Python mean | Python least | `gmpy2` mean |
|---|---|---|---|---|---|---|---|
| `HugeInt`: 3000 factorial, 9,131 digits | 1.33 ms | 16.49 µs | 1.29 ms | 3.8 MB | 1.60 ms | 1.56 ms | 294.70 µs |
| `HugeInt`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.41 ms | 21.28 µs | 1.38 ms | 3.7 MB | 1.54 ms | 1.51 ms | 1.11 ms |
| `Decimal`: 1,000,000 prices summed with tax, then split three ways | 118.74 ms | 390.28 µs | 118.09 ms | 3.2 MB | 163.97 ms | 163.47 ms | – |
| `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 67.75 ms | 134.64 µs | 67.52 ms | 3.2 MB | 82.07 ms | 81.73 ms | – |
| `HugeDecimal`: 2,000 years of exact 5% interest, 4,048 digits | 403.34 µs | 9.11 µs | 395.12 µs | 3.5 MB | 904.90 µs | 855.42 µs | – |
| `HugeDecimal`: the money sums, kept exactly | 79.48 ms | 2.13 ms | 75.15 ms | 3.2 MB | 166.18 ms | 164.30 ms | – |
| the money sums in `Float`s, as a yardstick | 10.68 ms | 132.53 µs | 10.39 ms | 3.1 MB | – | – | – |

## Door calls through C (D136, D152), Purpose

A loop calling a host door 1,000,000 times, each call handing it two integers it multiplies and adds to a total; the time is the best of seven runs, divided by the calls. Wax's door is written in C, through Wax's C API (`crates/wax-c/tests/api_test.c`), and in Rust, which the C API aims to match. `LuaJIT`'s is a C function registered with its C API, reading its numbers with `luaL_checkinteger`, as Wax's door checks their kinds (`bench/drivers/doors.luajit.c`). Luau's C library isn't installed here, so it has no row.

| Engine | Door written in | Each call | Notes |
|---|---|---|---|
| Wax | C | 12 ns | |
| Wax | Rust | 9 ns | |
| LuaJIT `-joff` | C | 7 ns | |
| LuaJIT (JIT) | C | 7 ns | |
