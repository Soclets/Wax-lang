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
- **How busy the machine was** (load averages over 1, 5 and 15 minutes): `{ 2.05 2.09 1.77 }` before, `{ 1.38 1.49 1.58 }` after. Other sessions were working on this machine during the run.
- **Runs:** each row is one process; `run` is called once (the first run), twice more to warm up, then 10 times, timed. The warmed-up Node and Java rows warm up 30 times instead; the from-cold Node row not at all.
- **Peak memory** is the whole process's, as the system reports it. **Load** is how long loading the script takes: inside the process for Wax (cold, then warm, when Wax reuses what it compiled for the same text), and as a whole process that starts, loads and stops for every engine.
- **Kinds:** Purpose isolates one thing; Normal is written plainly; Ceil is tuned. `Ceil.source` runs the tuned program on the usual build. `Ceil.machine` builds Wax's VM for this exact CPU, `Ceil.program` builds it with a profile of the benchmarks' own run, and `Ceil.machine.program` does both; a script is never compiled for a CPU (D46), so those apply to the VM. Luau, LuaJIT, Node and Java are the installed builds in every kind.

## D57's goals, judged Normal against Normal (D58)

| Goal | Benchmark | Wax | Against | Verdict |
|---|---|---|---|---|
| 1. Faster than Luau's interpreter | `fib(32)`, recursive | 32.20 ms | 71.32 ms | **met**: Wax takes 45% of its time |
| 1. Faster than Luau's interpreter | n-body, 100,000 steps | 51.62 ms | 68.78 ms | **met**: Wax takes 75% of its time |
| 1. Faster than Luau's interpreter | spectral-norm, size 200 | 18.51 ms | 27.10 ms | **met**: Wax takes 68% of its time |
| 1. Faster than Luau's interpreter | fannkuch-redux, 9 | 98.06 ms | 207.73 ms | **met**: Wax takes 47% of its time |
| 1. Faster than Luau's interpreter | word count, 500,000 words | 24.44 ms | 29.75 ms | **met**: Wax takes 82% of its time |
| 1. Faster than Luau's interpreter | text building, 20,000 joins | 334.72 µs | 160.36 ms | **met**: Wax takes 0.2% of its time |
| 1. Faster than Luau's interpreter | binary-trees, depth 14 | 102.17 ms | 128.42 ms | **met**: Wax takes 80% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.25 ms | 3.52 ms | **met**: Wax takes 64% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, resuming each | 21 ns | 33 ns | **met**: Wax takes 63% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from the same text | 154 ns | 180 ns | **met**: Wax takes 86% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from a text of its own | 4.67 µs | 4.73 µs | **met**: Wax takes 99% of its time |
| 1. Faster than LuaJIT's interpreter | `fib(32)`, recursive | 32.20 ms | 33.49 ms | **met**: Wax takes 96% of its time |
| 1. Faster than LuaJIT's interpreter | n-body, 100,000 steps | 51.62 ms | 71.31 ms | **met**: Wax takes 72% of its time |
| 1. Faster than LuaJIT's interpreter | spectral-norm, size 200 | 18.51 ms | 46.00 ms | **met**: Wax takes 40% of its time |
| 1. Faster than LuaJIT's interpreter | fannkuch-redux, 9 | 98.06 ms | 145.82 ms | **met**: Wax takes 67% of its time |
| 1. Faster than LuaJIT's interpreter | word count, 500,000 words | 24.44 ms | 32.66 ms | **met**: Wax takes 75% of its time |
| 1. Faster than LuaJIT's interpreter | text building, 20,000 joins | 334.72 µs | 42.63 ms | **met**: Wax takes 0.8% of its time |
| 1. Faster than LuaJIT's interpreter | binary-trees, depth 14 | 102.17 ms | 126.32 ms | **met**: Wax takes 81% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.25 ms | 2.94 ms | **met**: Wax takes 77% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, resuming each | 21 ns | 28 ns | **met**: Wax takes 76% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from the same text | 154 ns | 182 ns | **met**: Wax takes 85% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from a text of its own | 4.67 µs | 1.79 µs | for reference, no target (D150) |
| D171, D176. Within twice LuaJIT loading its own bytecode | patrolling scripts, loading each from a compiled file of its own | 529 ns | 294 ns | **met**: Wax takes 180% of its time |
| D176. Loading the same compiled file again | patrolling scripts, each loaded from one `.waxc` file, reusing what was verified | 129 ns | | for reference, no target |
| D171. Checking a `.waxc` file's signature, once per file | patrolling scripts, loading each signed file of its own, signature checked | 39.13 µs | | for reference, no target |
| D152. A door call through C as fast as a Rust door | 1,000,000 door calls from a loop | 11 ns | a Rust door: 9 ns; LuaJIT's C API: 7 ns | an aim, no target: 1.3× a Rust door's time |
| D155. Faster than Python's built-ins | `HugeInt`: 3000 factorial, 9,131 digits | 1.32 ms | 1.56 ms | **met**: Wax takes 85% of its time |
| D155. Faster than Python's built-ins | `HugeInt`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.36 ms | 1.51 ms | **met**: Wax takes 90% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 prices summed with tax, then split three ways | 116.71 ms | 163.05 ms | **met**: Wax takes 72% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 65.88 ms | 79.88 ms | **met**: Wax takes 82% of its time |
| D155. Faster than Python's built-ins | `HugeDecimal`: 2,000 years of exact 5% interest, 4,048 digits | 398.63 µs | 908.13 µs | **met**: Wax takes 44% of its time |
| D155. Faster than Python's built-ins | `HugeDecimal`: the money sums, kept exactly | 78.91 ms | 161.51 ms | **met**: Wax takes 49% of its time |
| 2. Faster than V8 `--jitless` | `fib(32)`, recursive | 32.20 ms | 94.95 ms | **met**: Wax takes 34% of its time |
| 2. Faster than V8 `--jitless` | n-body, 100,000 steps | 51.62 ms | 175.59 ms | **met**: Wax takes 29% of its time |
| 2. Within twice V8 `--jitless` | word count, 500,000 words | 24.44 ms | 50.89 ms | **met**: Wax takes 48% of its time |
| 2. Within twice V8 `--jitless` | text building, 20,000 joins | 334.72 µs | 500.74 µs | **met**: Wax takes 67% of its time |
| 6. Pausing costs about as much as a call | patrolling scripts | resume 21 ns | host call 39 ns | **met** |
| 5. Thousands of scripts, each costing kilobytes | patrolling scripts | 512 B each, counted | | **met** |

Goal 3, full V8 with its JITs, has no target, nor has LuaJIT with its JIT (D142): their rows are in every table for reference. Loading a script from a text of its own is judged against Luau's interpreter alone, with LuaJIT's shown beside it (D150). Goal 7 holds for every number here: every check was on, except in the table that measures what the checks cost.

## Java's interpreter, for reference, Normal against Normal

HotSpot's bytecode interpreter alone (`java -Xint`), each program compiled by `javac` before it runs, with Luau's interpreter beside it. No goal is set against Java; these are measured only.

| Benchmark | Wax | Java `-Xint` | Luau (interpreter) | Wax's share of Java's time |
|---|---|---|---|---|
| `fib(32)`, recursive | 32.20 ms | 90.39 ms | 71.32 ms | 36% |
| n-body, 100,000 steps | 51.62 ms | 61.27 ms | 68.78 ms | 84% |
| spectral-norm, size 200 | 18.51 ms | 26.62 ms | 27.10 ms | 70% |
| fannkuch-redux, 9 | 98.06 ms | 126.31 ms | 207.73 ms | 78% |
| word count, 500,000 words | 24.44 ms | 808.22 ms | 29.75 ms | 3.0% |
| text building, 20,000 joins | 334.72 µs | 113.48 ms | 160.36 ms | 0.3% |
| binary-trees, depth 14 | 102.17 ms | 161.44 ms | 128.42 ms | 63% |

## `fib(32)`, recursive

Tests: calls. Purpose isolates calls alone: a procedure calling itself 1,000 deep, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 85.27 ms | 558.26 µs | 84.77 ms | 106.74 ms | 3.1 MB | 372 B | 911.92 µs cold, 458 ns warm; 2.63 ms as a whole process | 32.0 KB counted by Wax; 176 B compiled |
| Luau (interpreter) | Purpose | 193.96 ms | 149.12 µs | 193.67 ms | 193.78 ms | 4.8 MB | 339 B | 5.13 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 89.70 ms | 1.37 ms | 87.36 ms | 87.41 ms | 1.9 MB | 339 B | 2.41 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 43.75 ms | 326.83 µs | 43.07 ms | 45.72 ms | 2.2 MB | 339 B | 2.47 ms as a whole process |  |
| Node `--jitless` | Purpose | 318.44 ms | 562.39 µs | 317.63 ms | 319.55 ms | 43.5 MB | 362 B | 18.34 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 123.81 ms | 252.36 µs | 123.59 ms | 128.18 ms | 49.6 MB | 362 B | 18.93 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 122.53 ms | 231.28 µs | 122.22 ms | 123.83 ms | 49.3 MB | 362 B | 18.18 ms as a whole process |  |
| Java `-Xint` | Purpose | 210.88 ms | 916.30 µs | 209.73 ms | 210.42 ms | 38.6 MB | 373 B | 16.39 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 42.19 ms | 112.86 µs | 42.09 ms | 44.55 ms | 42.2 MB | 373 B | 16.96 ms as a whole process |  |
| Wax | Normal | 32.20 ms | 464.23 µs | 31.68 ms | 31.28 ms | 3.0 MB | 161 B | 90.58 µs cold, 292 ns warm; 2.56 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled |
| Luau (interpreter) | Normal | 71.32 ms | 305.40 µs | 70.83 ms | 71.83 ms | 4.8 MB | 143 B | 4.96 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 33.49 ms | 93.01 µs | 33.36 ms | 33.26 ms | 1.9 MB | 143 B | 2.48 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 7.72 ms | 25.45 µs | 7.67 ms | 8.00 ms | 2.2 MB | 143 B | 2.40 ms as a whole process |  |
| Node `--jitless` | Normal | 94.95 ms | 266.49 µs | 94.63 ms | 94.88 ms | 43.5 MB | 137 B | 18.47 ms as a whole process |  |
| Node (JIT), from cold | Normal | 9.46 ms | 235.55 µs | 9.30 ms | 10.82 ms | 48.8 MB | 137 B | 18.34 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 9.35 ms | 54.39 µs | 9.30 ms | 9.71 ms | 48.7 MB | 137 B | 18.14 ms as a whole process |  |
| Java `-Xint` | Normal | 90.39 ms | 794.46 µs | 89.05 ms | 88.77 ms | 38.5 MB | 153 B | 16.49 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 2.93 ms | 57.87 µs | 2.89 ms | 3.22 ms | 42.0 MB | 153 B | 16.98 ms as a whole process |  |
| Wax | Ceil.source | 31.13 ms | 444.73 µs | 30.27 ms | 30.79 ms | 3.0 MB | 161 B | 90.58 µs cold, 250 ns warm; 2.73 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 28.32 ms | 263.08 µs | 27.91 ms | 52.09 ms | 3.0 MB | 161 B | 1.25 ms cold, 667 ns warm; 2.60 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.program | 30.44 ms | 371.05 µs | 30.02 ms | 54.21 ms | 2.6 MB | 161 B | 812.88 µs cold, 500 ns warm; 2.49 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 29.55 ms | 447.95 µs | 28.64 ms | 55.99 ms | 2.7 MB | 161 B | 765.88 µs cold, 416 ns warm; 2.56 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 71.76 ms | 173.10 µs | 71.42 ms | 72.76 ms | 4.8 MB | 143 B | 4.90 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 33.53 ms | 98.54 µs | 33.31 ms | 33.83 ms | 1.9 MB | 143 B | 2.43 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 7.26 ms | 15.89 µs | 7.24 ms | 7.40 ms | 2.2 MB | 143 B | 2.40 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 93.26 ms | 515.50 µs | 92.37 ms | 96.80 ms | 43.4 MB | 137 B | 17.96 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 10.20 ms | 611.04 µs | 9.31 ms | 10.61 ms | 48.7 MB | 137 B | 18.54 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 9.91 ms | 625.42 µs | 9.31 ms | 10.45 ms | 48.6 MB | 137 B | 18.89 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 89.54 ms | 240.19 µs | 89.17 ms | 88.89 ms | 38.5 MB | 153 B | 16.08 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 2.94 ms | 48.49 µs | 2.89 ms | 3.28 ms | 41.9 MB | 153 B | 16.88 ms as a whole process | the Normal program stands in |

## n-body, 100,000 steps

Tests: float maths, records. Purpose isolates float maths on one record's fields, 5,000,000 times, with nothing called or allocated.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 51.88 ms | 938.75 µs | 50.21 ms | 53.53 ms | 3.1 MB | 533 B | 129.71 µs cold, 250 ns warm; 2.51 ms as a whole process | 512 B counted by Wax; 232 B compiled |
| Luau (interpreter) | Purpose | 91.26 ms | 385.42 µs | 90.90 ms | 90.37 ms | 4.8 MB | 433 B | 5.04 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 76.14 ms | 526.83 µs | 75.50 ms | 75.90 ms | 1.9 MB | 433 B | 2.45 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 6.67 ms | 39.03 µs | 6.57 ms | 6.71 ms | 2.1 MB | 433 B | 2.44 ms as a whole process |  |
| Node `--jitless` | Purpose | 243.20 ms | 377.36 µs | 242.61 ms | 244.85 ms | 46.6 MB | 460 B | 18.66 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 18.68 ms | 139.98 µs | 18.35 ms | 19.23 ms | 50.7 MB | 460 B | 18.79 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 18.52 ms | 135.54 µs | 18.26 ms | 18.82 ms | 50.5 MB | 460 B | 18.04 ms as a whole process |  |
| Java `-Xint` | Purpose | 96.56 ms | 1.33 ms | 95.14 ms | 95.88 ms | 38.6 MB | 522 B | 16.39 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 5.98 ms | 111.04 µs | 5.80 ms | 17.37 ms | 42.0 MB | 522 B | 17.00 ms as a whole process |  |
| Wax | Normal | 51.62 ms | 598.24 µs | 50.99 ms | 52.00 ms | 3.6 MB | 3.5 KB | 294.83 µs cold, 291 ns warm; 2.75 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Luau (interpreter) | Normal | 68.78 ms | 145.07 µs | 68.53 ms | 69.08 ms | 4.8 MB | 3.0 KB | 5.23 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 71.31 ms | 384.27 µs | 70.82 ms | 71.31 ms | 1.9 MB | 3.0 KB | 2.53 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 5.17 ms | 23.79 µs | 5.13 ms | 5.36 ms | 2.2 MB | 3.0 KB | 2.37 ms as a whole process |  |
| Node `--jitless` | Normal | 175.59 ms | 3.53 ms | 171.62 ms | 180.91 ms | 48.3 MB | 3.1 KB | 18.55 ms as a whole process |  |
| Node (JIT), from cold | Normal | 3.84 ms | 14.09 µs | 3.82 ms | 5.97 ms | 52.2 MB | 3.1 KB | 18.28 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 3.84 ms | 13.82 µs | 3.82 ms | 5.63 ms | 52.2 MB | 3.1 KB | 18.59 ms as a whole process |  |
| Java `-Xint` | Normal | 61.27 ms | 905.14 µs | 60.18 ms | 62.64 ms | 38.6 MB | 3.4 KB | 16.50 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 3.46 ms | 63.87 µs | 3.40 ms | 7.63 ms | 43.7 MB | 3.4 KB | 17.18 ms as a whole process |  |
| Wax | Ceil.source | 48.74 ms | 281.58 µs | 48.22 ms | 50.77 ms | 3.5 MB | 3.5 KB | 279.50 µs cold, 375 ns warm; 2.95 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.machine | 47.26 ms | 666.16 µs | 46.09 ms | 49.29 ms | 3.5 MB | 3.5 KB | 306.62 µs cold, 334 ns warm; 2.85 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.program | 41.08 ms | 262.22 µs | 40.80 ms | 41.89 ms | 3.2 MB | 3.5 KB | 313.12 µs cold, 250 ns warm; 2.61 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.machine.program | 41.34 ms | 147.96 µs | 41.12 ms | 42.59 ms | 3.2 MB | 3.5 KB | 291.12 µs cold, 291 ns warm; 2.69 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Luau (interpreter) | Ceil.source | 69.15 ms | 681.75 µs | 68.63 ms | 69.28 ms | 4.8 MB | 3.0 KB | 5.24 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 70.97 ms | 367.52 µs | 70.42 ms | 70.66 ms | 1.9 MB | 3.0 KB | 2.59 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 5.22 ms | 36.62 µs | 5.17 ms | 5.38 ms | 2.2 MB | 3.0 KB | 2.39 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 174.45 ms | 3.55 ms | 170.38 ms | 177.37 ms | 48.2 MB | 3.1 KB | 18.28 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 3.84 ms | 13.52 µs | 3.82 ms | 5.64 ms | 52.2 MB | 3.1 KB | 18.36 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 3.84 ms | 14.44 µs | 3.81 ms | 5.66 ms | 52.3 MB | 3.1 KB | 18.25 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 60.30 ms | 87.67 µs | 60.17 ms | 62.09 ms | 38.6 MB | 3.4 KB | 16.51 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 3.46 ms | 54.04 µs | 3.40 ms | 7.64 ms | 43.7 MB | 3.4 KB | 17.00 ms as a whole process | the Normal program stands in |

## spectral-norm, size 200

Tests: loops, arrays, floats. Purpose isolates a loop over a list of 1,000 floats, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 13.75 ms | 78.88 µs | 13.63 ms | 13.80 ms | 3.2 MB | 394 B | 118.00 µs cold, 292 ns warm; 2.51 ms as a whole process | 8.5 KB counted by Wax; 216 B compiled |
| Luau (interpreter) | Purpose | 44.94 ms | 394.51 µs | 44.55 ms | 44.76 ms | 4.8 MB | 366 B | 4.98 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 76.49 ms | 55.29 µs | 76.41 ms | 76.45 ms | 2.0 MB | 366 B | 2.53 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 22.68 ms | 136.32 µs | 22.49 ms | 22.93 ms | 2.2 MB | 366 B | 2.39 ms as a whole process |  |
| Node `--jitless` | Purpose | 360.07 ms | 5.20 ms | 354.98 ms | 366.13 ms | 48.7 MB | 398 B | 18.34 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 34.15 ms | 36.31 ms | 15.46 ms | 20.14 ms | 52.8 MB | 398 B | 18.63 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 14.44 ms | 421.65 µs | 14.17 ms | 18.98 ms | 55.4 MB | 398 B | 18.53 ms as a whole process |  |
| Java `-Xint` | Purpose | 76.55 ms | 2.20 ms | 73.82 ms | 77.39 ms | 38.6 MB | 426 B | 16.62 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 9.57 ms | 132.38 µs | 9.42 ms | 12.27 ms | 42.4 MB | 426 B | 17.04 ms as a whole process |  |
| Wax | Normal | 18.51 ms | 335.26 µs | 18.03 ms | 18.63 ms | 3.3 MB | 1.2 KB | 166.92 µs cold, 250 ns warm; 2.75 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled |
| Luau (interpreter) | Normal | 27.10 ms | 499.82 µs | 26.25 ms | 27.35 ms | 4.8 MB | 981 B | 5.07 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 46.00 ms | 452.27 µs | 45.03 ms | 46.03 ms | 2.0 MB | 981 B | 2.52 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 1.55 ms | 68.25 µs | 1.50 ms | 1.68 ms | 2.3 MB | 981 B | 2.32 ms as a whole process |  |
| Node `--jitless` | Normal | 63.87 ms | 155.95 µs | 63.61 ms | 63.28 ms | 48.5 MB | 1.0 KB | 18.17 ms as a whole process |  |
| Node (JIT), from cold | Normal | 1.59 ms | 157.31 µs | 1.49 ms | 3.66 ms | 52.9 MB | 1.0 KB | 18.50 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 1.67 ms | 22.34 µs | 1.62 ms | 3.21 ms | 53.0 MB | 1.0 KB | 17.99 ms as a whole process |  |
| Java `-Xint` | Normal | 26.62 ms | 302.67 µs | 26.27 ms | 26.53 ms | 39.4 MB | 1.1 KB | 16.44 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 673.84 µs | 44.49 µs | 654.88 µs | 4.74 ms | 44.8 MB | 1.1 KB | 17.02 ms as a whole process |  |
| Wax | Ceil.source | 18.81 ms | 184.94 µs | 18.61 ms | 18.83 ms | 3.4 MB | 1.2 KB | 167.25 µs cold, 292 ns warm; 2.65 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 18.14 ms | 119.92 µs | 17.95 ms | 18.22 ms | 3.4 MB | 1.2 KB | 165.46 µs cold, 208 ns warm; 2.60 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.program | 19.47 ms | 233.82 µs | 19.15 ms | 19.52 ms | 3.0 MB | 1.2 KB | 144.46 µs cold, 250 ns warm; 2.65 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 18.96 ms | 92.11 µs | 18.87 ms | 19.57 ms | 3.0 MB | 1.2 KB | 146.88 µs cold, 167 ns warm; 2.75 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 27.34 ms | 482.13 µs | 26.46 ms | 27.34 ms | 4.8 MB | 981 B | 5.03 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 47.38 ms | 1.33 ms | 45.40 ms | 47.91 ms | 2.0 MB | 981 B | 2.57 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.52 ms | 9.28 µs | 1.51 ms | 1.67 ms | 2.3 MB | 981 B | 2.38 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 63.67 ms | 253.97 µs | 63.25 ms | 63.44 ms | 48.7 MB | 1.0 KB | 18.67 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 1.59 ms | 183.57 µs | 1.46 ms | 3.27 ms | 53.0 MB | 1.0 KB | 18.43 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 1.63 ms | 43.64 µs | 1.59 ms | 3.34 ms | 52.9 MB | 1.0 KB | 18.22 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 25.90 ms | 257.92 µs | 25.38 ms | 26.21 ms | 39.3 MB | 1.1 KB | 16.39 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 675.78 µs | 47.15 µs | 654.92 µs | 4.40 ms | 44.7 MB | 1.1 KB | 16.77 ms as a whole process | the Normal program stands in |

## fannkuch-redux, 9

Tests: array shuffling, `Int` maths. Purpose isolates reversing a list of 16 integers in place, 1,000,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 76.12 ms | 402.80 µs | 75.69 ms | 76.17 ms | 3.0 MB | 594 B | 114.08 µs cold, 291 ns warm; 2.47 ms as a whole process | 688 B counted by Wax; 280 B compiled |
| Luau (interpreter) | Purpose | 87.46 ms | 1.49 ms | 85.54 ms | 87.06 ms | 4.8 MB | 518 B | 4.96 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 52.44 ms | 491.08 µs | 51.87 ms | 53.65 ms | 1.9 MB | 518 B | 2.46 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 6.15 ms | 58.09 µs | 6.08 ms | 6.17 ms | 2.2 MB | 518 B | 2.48 ms as a whole process |  |
| Node `--jitless` | Purpose | 142.91 ms | 491.40 µs | 142.28 ms | 144.27 ms | 43.5 MB | 563 B | 18.65 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 3.65 ms | 54.03 µs | 3.61 ms | 4.73 ms | 49.5 MB | 563 B | 18.67 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 3.65 ms | 53.08 µs | 3.60 ms | 4.40 ms | 49.4 MB | 563 B | 18.19 ms as a whole process |  |
| Java `-Xint` | Purpose | 88.53 ms | 1.76 ms | 86.42 ms | 84.83 ms | 38.5 MB | 573 B | 16.36 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 3.47 ms | 53.34 µs | 3.43 ms | 5.79 ms | 42.1 MB | 573 B | 17.09 ms as a whole process |  |
| Wax | Normal | 98.06 ms | 120.67 µs | 97.93 ms | 98.44 ms | 3.3 MB | 1.8 KB | 171.50 µs cold, 292 ns warm; 2.64 ms as a whole process | 984 B counted by Wax; 664 B compiled |
| Luau (interpreter) | Normal | 207.73 ms | 1.76 ms | 202.75 ms | 209.45 ms | 4.8 MB | 1.7 KB | 5.15 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 145.82 ms | 330.71 µs | 145.23 ms | 144.84 ms | 2.0 MB | 1.7 KB | 2.49 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 48.15 ms | 350.02 µs | 47.53 ms | 47.94 ms | 2.3 MB | 1.7 KB | 2.37 ms as a whole process |  |
| Node `--jitless` | Normal | 153.56 ms | 631.99 µs | 152.90 ms | 153.99 ms | 45.5 MB | 1.7 KB | 18.04 ms as a whole process |  |
| Node (JIT), from cold | Normal | 14.77 ms | 176.00 µs | 14.54 ms | 16.34 ms | 52.2 MB | 1.7 KB | 18.30 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 14.62 ms | 49.15 µs | 14.54 ms | 15.95 ms | 52.3 MB | 1.7 KB | 18.37 ms as a whole process |  |
| Java `-Xint` | Normal | 126.31 ms | 608.24 µs | 125.53 ms | 128.27 ms | 51.3 MB | 1.7 KB | 16.27 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 12.52 ms | 122.44 µs | 12.36 ms | 20.86 ms | 82.1 MB | 1.7 KB | 17.07 ms as a whole process |  |
| Wax | Ceil.source | 98.00 ms | 106.75 µs | 97.82 ms | 97.91 ms | 3.3 MB | 1.8 KB | 172.04 µs cold, 250 ns warm; 2.79 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 97.73 ms | 211.84 µs | 97.36 ms | 97.75 ms | 3.4 MB | 1.8 KB | 164.96 µs cold, 250 ns warm; 2.83 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.program | 102.86 ms | 102.73 µs | 102.66 ms | 103.14 ms | 3.0 MB | 1.8 KB | 136.67 µs cold, 250 ns warm; 2.68 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 104.04 ms | 178.37 µs | 103.76 ms | 104.81 ms | 3.0 MB | 1.8 KB | 144.50 µs cold, 209 ns warm; 2.63 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 208.07 ms | 1.94 ms | 202.60 ms | 209.19 ms | 4.8 MB | 1.7 KB | 5.10 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 144.50 ms | 346.22 µs | 143.71 ms | 144.29 ms | 2.0 MB | 1.7 KB | 2.51 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 47.96 ms | 347.10 µs | 47.43 ms | 47.81 ms | 2.3 MB | 1.7 KB | 2.33 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 155.60 ms | 228.90 µs | 155.36 ms | 156.65 ms | 45.4 MB | 1.7 KB | 18.64 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 13.98 ms | 75.79 µs | 13.86 ms | 15.38 ms | 52.2 MB | 1.7 KB | 18.00 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 13.99 ms | 109.71 µs | 13.74 ms | 15.51 ms | 52.3 MB | 1.7 KB | 18.54 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 128.25 ms | 1.65 ms | 126.54 ms | 129.98 ms | 51.2 MB | 1.7 KB | 16.50 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 12.54 ms | 91.81 µs | 12.35 ms | 17.86 ms | 75.3 MB | 1.7 KB | 17.01 ms as a whole process | the Normal program stands in |

## word count, 500,000 words

Tests: `Dict` and `Text`. Purpose isolates looking up and counting 1,000 text keys in a `Dict`, 5,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 58.78 ms | 1.15 ms | 57.08 ms | 58.51 ms | 3.6 MB | 527 B | 121.21 µs cold, 375 ns warm; 2.63 ms as a whole process | 162.0 KB counted by Wax; 328 B compiled |
| Luau (interpreter) | Purpose | 62.74 ms | 147.09 µs | 62.52 ms | 62.68 ms | 4.8 MB | 540 B | 5.04 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 27.48 ms | 65.22 µs | 27.39 ms | 28.23 ms | 2.2 MB | 540 B | 2.51 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 5.21 ms | 29.21 µs | 5.18 ms | 5.34 ms | 2.4 MB | 540 B | 2.38 ms as a whole process |  |
| Node `--jitless` | Purpose | 235.88 ms | 1.44 ms | 233.52 ms | 240.12 ms | 48.9 MB | 514 B | 18.45 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 87.17 ms | 23.76 ms | 65.28 ms | 91.32 ms | 52.6 MB | 514 B | 18.43 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 64.56 ms | 809.40 µs | 63.78 ms | 88.07 ms | 52.7 MB | 514 B | 18.99 ms as a whole process |  |
| Java `-Xint` | Purpose | 2068.96 ms | 31.33 ms | 2040.45 ms | 2007.52 ms | 53.8 MB | 588 B | 16.28 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 36.04 ms | 768.20 µs | 34.76 ms | 62.34 ms | 156.8 MB | 588 B | 16.88 ms as a whole process |  |
| Wax | Normal | 24.44 ms | 112.32 µs | 24.21 ms | 24.45 ms | 4.3 MB | 547 B | 119.75 µs cold, 458 ns warm; 2.58 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled |
| Luau (interpreter) | Normal | 29.75 ms | 150.97 µs | 29.36 ms | 29.74 ms | 6.0 MB | 478 B | 5.01 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 32.66 ms | 1.23 ms | 30.80 ms | 30.19 ms | 3.0 MB | 478 B | 2.39 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 12.27 ms | 445.49 µs | 11.76 ms | 12.86 ms | 3.4 MB | 478 B | 2.43 ms as a whole process |  |
| Node `--jitless` | Normal | 50.89 ms | 294.83 µs | 50.56 ms | 52.59 ms | 56.6 MB | 477 B | 18.55 ms as a whole process |  |
| Node (JIT), from cold | Normal | 34.84 ms | 205.98 µs | 34.55 ms | 35.72 ms | 62.7 MB | 477 B | 18.35 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 34.73 ms | 165.52 µs | 34.48 ms | 35.03 ms | 88.1 MB | 477 B | 18.08 ms as a whole process |  |
| Java `-Xint` | Normal | 808.22 ms | 1.50 ms | 805.63 ms | 813.21 ms | 54.2 MB | 527 B | 16.38 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 14.70 ms | 204.22 µs | 14.41 ms | 31.76 ms | 159.4 MB | 527 B | 16.90 ms as a whole process |  |
| Wax | Ceil.source | 24.34 ms | 44.98 µs | 24.26 ms | 24.44 ms | 4.3 MB | 547 B | 118.38 µs cold, 416 ns warm; 2.60 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 24.29 ms | 134.20 µs | 24.02 ms | 24.36 ms | 4.3 MB | 547 B | 121.12 µs cold, 292 ns warm; 2.70 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.program | 22.60 ms | 80.14 µs | 22.45 ms | 22.34 ms | 4.1 MB | 547 B | 93.96 µs cold, 250 ns warm; 2.53 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 26.80 ms | 5.60 ms | 22.07 ms | 28.02 ms | 4.1 MB | 547 B | 112.33 µs cold, 166 ns warm; 2.66 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 29.72 ms | 186.08 µs | 29.27 ms | 29.70 ms | 6.0 MB | 478 B | 4.83 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 31.26 ms | 858.44 µs | 29.74 ms | 33.31 ms | 3.0 MB | 478 B | 2.32 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 12.05 ms | 738.92 µs | 11.19 ms | 11.60 ms | 3.4 MB | 478 B | 2.60 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 50.63 ms | 172.97 µs | 50.42 ms | 52.02 ms | 56.6 MB | 477 B | 17.91 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 34.69 ms | 339.34 µs | 34.27 ms | 35.72 ms | 62.6 MB | 477 B | 18.18 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 34.89 ms | 299.46 µs | 34.44 ms | 35.37 ms | 88.3 MB | 477 B | 18.45 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 803.62 ms | 2.20 ms | 800.00 ms | 808.67 ms | 54.1 MB | 527 B | 16.20 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 14.58 ms | 128.29 µs | 14.44 ms | 31.83 ms | 159.5 MB | 527 B | 16.85 ms as a whole process | the Normal program stands in |

## text building, 20,000 joins

Tests: joining text many times. Purpose isolates one text growing by two characters, 30,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 287.82 µs | 1.65 µs | 285.79 µs | 313.12 µs | 3.3 MB | 216 B | 84.38 µs cold, 333 ns warm; 2.55 ms as a whole process | 64.6 KB counted by Wax; 96 B compiled |
| Luau (interpreter) | Purpose | 143.18 ms | 326.28 µs | 142.63 ms | 144.84 ms | 9.8 MB | 195 B | 5.03 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 32.13 ms | 127.18 µs | 32.04 ms | 31.28 ms | 3.5 MB | 195 B | 2.36 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 20.41 ms | 78.84 µs | 20.32 ms | 20.78 ms | 3.8 MB | 195 B | 2.49 ms as a whole process |  |
| Node `--jitless` | Purpose | 374.57 µs | 136.92 µs | 261.62 µs | 1.01 ms | 52.5 MB | 223 B | 18.24 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 208.33 µs | 146.71 µs | 83.79 µs | 872.58 µs | 57.9 MB | 223 B | 17.80 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 166.03 µs | 164.16 µs | 55.92 µs | 895.33 µs | 58.7 MB | 223 B | 18.70 ms as a whole process |  |
| Java `-Xint` | Purpose | 101.30 ms | 289.51 µs | 100.91 ms | 120.53 ms | 399.0 MB | 234 B | 16.29 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 26.11 ms | 207.04 µs | 25.85 ms | 48.83 ms | 1 GB | 234 B | 16.90 ms as a whole process |  |
| Wax | Normal | 334.72 µs | 7.09 µs | 330.04 µs | 362.46 µs | 3.5 MB | 186 B | 88.79 µs cold, 375 ns warm; 2.52 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled |
| Luau (interpreter) | Normal | 160.36 ms | 255.80 µs | 159.95 ms | 162.64 ms | 11.8 MB | 138 B | 5.04 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 42.63 ms | 471.36 µs | 41.82 ms | 41.18 ms | 4.9 MB | 138 B | 2.41 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 19.37 ms | 215.21 µs | 19.12 ms | 20.11 ms | 5.2 MB | 138 B | 2.47 ms as a whole process |  |
| Node `--jitless` | Normal | 500.74 µs | 339.68 µs | 256.38 µs | 1.11 ms | 61.6 MB | 155 B | 18.47 ms as a whole process |  |
| Node (JIT), from cold | Normal | 480.92 µs | 468.30 µs | 122.96 µs | 1.06 ms | 65.5 MB | 155 B | 18.99 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 293.42 µs | 325.45 µs | 132.92 µs | 1.06 ms | 69.5 MB | 155 B | 19.04 ms as a whole process |  |
| Java `-Xint` | Normal | 113.48 ms | 208.81 µs | 113.22 ms | 134.47 ms | 399.2 MB | 169 B | 16.20 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 32.04 ms | 245.40 µs | 31.72 ms | 56.95 ms | 1 GB | 169 B | 16.61 ms as a whole process |  |
| Wax | Ceil.source | 329.96 µs | 2.59 µs | 326.12 µs | 359.00 µs | 3.5 MB | 186 B | 88.92 µs cold, 417 ns warm; 2.66 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 337.78 µs | 2.99 µs | 334.75 µs | 380.21 µs | 3.5 MB | 186 B | 88.79 µs cold, 334 ns warm; 2.64 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.program | 277.86 µs | 3.10 µs | 275.08 µs | 298.58 µs | 3.2 MB | 186 B | 64.67 µs cold, 333 ns warm; 2.51 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 281.79 µs | 1.64 µs | 280.00 µs | 298.92 µs | 3.2 MB | 186 B | 72.17 µs cold, 250 ns warm; 2.45 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 160.45 ms | 267.29 µs | 160.08 ms | 162.60 ms | 11.4 MB | 138 B | 4.83 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 41.83 ms | 369.06 µs | 41.54 ms | 41.32 ms | 5.1 MB | 138 B | 2.30 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 19.29 ms | 128.97 µs | 19.06 ms | 19.91 ms | 5.2 MB | 138 B | 2.44 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 506.54 µs | 337.36 µs | 258.88 µs | 1.11 ms | 61.6 MB | 155 B | 18.47 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 488.52 µs | 479.76 µs | 123.58 µs | 1.06 ms | 65.4 MB | 155 B | 18.85 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 275.88 µs | 328.13 µs | 122.79 µs | 1.05 ms | 69.5 MB | 155 B | 18.27 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 10.96 ms | 151.39 µs | 10.76 ms | 11.01 ms | 42.7 MB | 322 B | 16.17 ms as a whole process |  |
| Java (JIT), warmed up | Ceil.source | 114.70 µs | 69.80 µs | 86.75 µs | 1.54 ms | 53.8 MB | 322 B | 16.85 ms as a whole process |  |

## binary-trees, depth 14

Tests: making and dropping heap values (joined by D72). Purpose isolates making and dropping a tree 10 deep, 2,000 times, never reading it.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 80.54 ms | 446.70 µs | 79.48 ms | 81.23 ms | 3.3 MB | 519 B | 115.38 µs cold, 292 ns warm; 2.74 ms as a whole process | 65.9 KB counted by Wax; 216 B compiled |
| Luau (interpreter) | Purpose | 94.85 ms | 297.79 µs | 94.26 ms | 95.08 ms | 4.8 MB | 411 B | 5.12 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 117.73 ms | 800.27 µs | 116.46 ms | 117.94 ms | 2.6 MB | 411 B | 2.40 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 93.74 ms | 1.19 ms | 92.18 ms | 93.14 ms | 2.9 MB | 411 B | 2.58 ms as a whole process |  |
| Node `--jitless` | Purpose | 74.63 ms | 185.01 µs | 74.26 ms | 78.23 ms | 59.8 MB | 444 B | 18.44 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 10.32 ms | 308.46 µs | 10.04 ms | 12.88 ms | 65.9 MB | 444 B | 18.15 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 10.29 ms | 592.04 µs | 9.98 ms | 12.87 ms | 115.0 MB | 444 B | 18.91 ms as a whole process |  |
| Java `-Xint` | Purpose | 150.48 ms | 233.86 µs | 149.95 ms | 152.85 ms | 70.0 MB | 595 B | 16.27 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 10.18 ms | 180.62 µs | 9.96 ms | 14.98 ms | 401.9 MB | 595 B | 17.02 ms as a whole process |  |
| Wax | Normal | 102.17 ms | 792.44 µs | 101.02 ms | 104.35 ms | 7.9 MB | 966 B | 144.29 µs cold, 292 ns warm; 2.72 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled |
| Luau (interpreter) | Normal | 128.42 ms | 1.27 ms | 126.05 ms | 129.82 ms | 41.0 MB | 799 B | 5.19 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 126.32 ms | 1.17 ms | 124.40 ms | 125.53 ms | 41.6 MB | 799 B | 2.46 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 81.65 ms | 1.15 ms | 80.43 ms | 81.35 ms | 43.0 MB | 799 B | 2.23 ms as a whole process |  |
| Node `--jitless` | Normal | 113.26 ms | 1.66 ms | 111.85 ms | 115.92 ms | 213.3 MB | 878 B | 18.52 ms as a whole process |  |
| Node (JIT), from cold | Normal | 14.08 ms | 849.36 µs | 13.27 ms | 16.79 ms | 129.8 MB | 878 B | 18.51 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 13.27 ms | 43.94 µs | 13.19 ms | 16.85 ms | 224.4 MB | 878 B | 18.37 ms as a whole process |  |
| Java `-Xint` | Normal | 161.44 ms | 524.17 µs | 160.79 ms | 163.62 ms | 86.9 MB | 1.0 KB | 16.37 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 9.70 ms | 241.80 µs | 9.47 ms | 17.19 ms | 518.2 MB | 1.0 KB | 16.92 ms as a whole process |  |
| Wax | Ceil.source | 101.74 ms | 466.28 µs | 101.31 ms | 103.34 ms | 7.9 MB | 966 B | 144.62 µs cold, 250 ns warm; 2.68 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 97.35 ms | 716.62 µs | 96.50 ms | 99.50 ms | 7.9 MB | 966 B | 140.50 µs cold, 291 ns warm; 2.71 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.program | 100.06 ms | 622.51 µs | 99.06 ms | 101.97 ms | 7.6 MB | 966 B | 117.38 µs cold, 208 ns warm; 2.58 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 101.14 ms | 955.37 µs | 99.55 ms | 105.49 ms | 7.6 MB | 966 B | 116.33 µs cold, 167 ns warm; 2.70 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 128.12 ms | 1.86 ms | 126.81 ms | 128.42 ms | 44.0 MB | 799 B | 5.10 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 127.59 ms | 823.08 µs | 126.00 ms | 126.69 ms | 40.6 MB | 799 B | 2.44 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 80.10 ms | 1.10 ms | 78.76 ms | 80.23 ms | 44.1 MB | 799 B | 2.44 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 112.70 ms | 1.87 ms | 110.86 ms | 115.08 ms | 213.5 MB | 878 B | 17.88 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 14.10 ms | 916.26 µs | 13.16 ms | 17.01 ms | 130.2 MB | 878 B | 18.40 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 13.25 ms | 48.67 µs | 13.17 ms | 16.83 ms | 224.2 MB | 878 B | 18.94 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 158.99 ms | 355.50 µs | 158.22 ms | 161.36 ms | 87.0 MB | 1.0 KB | 16.38 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 9.67 ms | 228.31 µs | 9.49 ms | 17.20 ms | 518.3 MB | 1.0 KB | 17.23 ms as a whole process | the Normal program stands in |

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
| Wax | Normal | 1061.57 ms | 352.98 µs | 1061.22 ms | 1032.10 ms | 7.1 MB | 5.8 KB | 380.42 µs cold, 458 ns warm; 2.81 ms as a whole process | 2.3 MB counted by Wax; 3.2 KB compiled |
| Luau (interpreter) | Normal | 1256.31 ms | 2.10 ms | 1253.98 ms | 1258.62 ms | 22.0 MB | 5.0 KB | 5.17 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 1466.29 ms | 19.38 ms | 1431.11 ms | 1440.91 ms | 14.7 MB | 5.0 KB | 2.55 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 552.84 ms | 5.38 ms | 544.52 ms | 536.87 ms | 19.2 MB | 5.0 KB | 2.56 ms as a whole process |  |

Wax takes 84% of Luau's interpreter's time here, for reference: D184 sets no goal.

## 1,000 patrolling scripts

Tests: loading, pausing, footprint. Each script is loaded from its own copy of the same text and paused in its patrol; then every one is resumed 100 times, and then a procedure of each is called 100 times. Purpose isolates pausing: one script, resumed 1000000 times. Each row is 10 whole processes. Loading is timed three ways: every script from a text of its own, so that nothing compiled is reused; every script from the same text, where Wax reuses what it compiled, and the other engines compile once and make each script from that; and every script from a compiled file of its own, a `.waxc` for Wax and `string.dump`'s bytecode, as `luajit -b` writes it, for LuaJIT (D171). Wax frees each script loaded from a text or a file of its own inside its timing, before loading the next.

| Engine | Kind | Load, each from its own text | Load, each from the same text | Load, each from a compiled file (D141) | Resume, each | Call, each | Memory, each script | Peak memory | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 58.03 µs (±9.04 µs, least 52.92 µs) | 15.26 µs (±3.27 µs, least 12.04 µs) | 7.68 µs (±4.50 µs, least 5.58 µs) | 20 ns (±0 ns, least 20 ns) | 38 ns (±0 ns, least 38 ns) | 512 B | 4.5 MB | counted by Wax |
| Luau (interpreter) | Purpose | 10.69 µs (±1.20 µs, least 9.08 µs) | 16.15 µs (±1.14 µs, least 14.83 µs) | ? | 41 ns (±1 ns, least 39 ns) | 21 ns (±2 ns, least 18 ns) | 3.0 KB | 4.8 MB | the engine's own heap |
| LuaJIT `-joff` | Purpose | 4.00 µs (±471 ns, least 3.00 µs) | 7.80 µs (±1.81 µs, least 5.00 µs) | 1.20 µs (±422 ns, least 1.00 µs) | 22 ns (±1 ns, least 20 ns) | 16 ns (±2 ns, least 14 ns) | 1.2 KB | 1.9 MB | the engine's own heap |
| LuaJIT (JIT) | Purpose | 3.80 µs (±632 ns, least 3.00 µs) | 7.20 µs (±1.55 µs, least 5.00 µs) | 1.30 µs (±483 ns, least 1.00 µs) | 13 ns (±0 ns, least 13 ns) | 0 ns (±0 ns, least 0 ns) | 1.2 KB | 2.2 MB | the engine's own heap |
| Node `--jitless` | Purpose | 29.53 µs (±8.26 µs, least 19.04 µs) | 61.73 µs (±79.17 µs, least 34.88 µs) | ? | 57 ns (±1 ns, least 55 ns) | 29 ns (±0 ns, least 29 ns) | 0 B | 45.9 MB | the engine's own heap |
| Node (JIT) | Purpose | 31.85 µs (±7.00 µs, least 18.62 µs) | 38.32 µs (±3.81 µs, least 34.12 µs) | ? | 8 ns (±0 ns, least 8 ns) | 2 ns (±0 ns, least 2 ns) | 0 B | 53.1 MB | the engine's own heap |
| Wax | Normal | 4.67 µs (±35 ns, least 4.63 µs) | 154 ns (±9 ns, least 144 ns) | 529 ns (±9 ns, least 519 ns) | 21 ns (±0 ns, least 21 ns) | 39 ns (±2 ns, least 38 ns) | 512 B | 9.9 MB | counted by Wax |
| Luau (interpreter) | Normal | 4.73 µs (±119 ns, least 4.58 µs) | 180 ns (±6 ns, least 171 ns) | ? | 33 ns (±1 ns, least 32 ns) | 17 ns (±1 ns, least 17 ns) | 2.0 KB | 6.3 MB | the engine's own heap |
| LuaJIT `-joff` | Normal | 1.79 µs (±60 ns, least 1.73 µs) | 182 ns (±12 ns, least 174 ns) | 294 ns (±17 ns, least 268 ns) | 28 ns (±1 ns, least 27 ns) | 15 ns (±2 ns, least 13 ns) | 1.0 KB | 5.2 MB | the engine's own heap |
| LuaJIT (JIT) | Normal | 1.79 µs (±21 ns, least 1.76 µs) | 349 ns (±10 ns, least 334 ns) | 507 ns (±9 ns, least 495 ns) | 89 ns (±1 ns, least 88 ns) | 99 ns (±1 ns, least 97 ns) | 1.0 KB | 6.1 MB | the engine's own heap |
| Node `--jitless` | Normal | 1.15 µs (±18 ns, least 1.12 µs) | 663 ns (±19 ns, least 644 ns) | ? | 50 ns (±1 ns, least 49 ns) | 23 ns (±0 ns, least 23 ns) | 643 B | 48.8 MB | the engine's own heap |
| Node (JIT) | Normal | 1.10 µs (±19 ns, least 1.08 µs) | 672 ns (±11 ns, least 650 ns) | ? | 22 ns (±0 ns, least 21 ns) | 6 ns (±1 ns, least 5 ns) | 643 B | 56.0 MB | the engine's own heap |
| Wax | Ceil.source | 4.68 µs (±64 ns, least 4.61 µs) | 155 ns (±6 ns, least 149 ns) | 526 ns (±6 ns, least 518 ns) | 21 ns (±0 ns, least 21 ns) | 38 ns (±0 ns, least 38 ns) | 512 B | 9.9 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.machine | 4.68 µs (±48 ns, least 4.63 µs) | 155 ns (±9 ns, least 143 ns) | 531 ns (±7 ns, least 521 ns) | 21 ns (±0 ns, least 20 ns) | 38 ns (±0 ns, least 38 ns) | 512 B | 9.9 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.program | 4.05 µs (±73 ns, least 3.97 µs) | 141 ns (±5 ns, least 130 ns) | 478 ns (±17 ns, least 446 ns) | 17 ns (±0 ns, least 17 ns) | 34 ns (±0 ns, least 34 ns) | 512 B | 9.6 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.machine.program | 4.02 µs (±41 ns, least 3.96 µs) | 144 ns (±3 ns, least 139 ns) | 471 ns (±13 ns, least 452 ns) | 18 ns (±1 ns, least 17 ns) | 35 ns (±0 ns, least 35 ns) | 512 B | 9.6 MB | counted by Wax; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 4.86 µs (±192 ns, least 4.66 µs) | 182 ns (±5 ns, least 173 ns) | ? | 33 ns (±1 ns, least 32 ns) | 17 ns (±1 ns, least 17 ns) | 2.0 KB | 6.3 MB | the engine's own heap; the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 1.77 µs (±11 ns, least 1.76 µs) | 183 ns (±8 ns, least 175 ns) | 278 ns (±6 ns, least 267 ns) | 27 ns (±1 ns, least 26 ns) | 15 ns (±1 ns, least 14 ns) | 1.0 KB | 5.2 MB | the engine's own heap; the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.79 µs (±19 ns, least 1.76 µs) | 372 ns (±44 ns, least 333 ns) | 494 ns (±18 ns, least 449 ns) | 90 ns (±2 ns, least 88 ns) | 99 ns (±3 ns, least 97 ns) | 1.0 KB | 6.1 MB | the engine's own heap; the Normal program stands in |
| Node `--jitless` | Ceil.source | 1.14 µs (±17 ns, least 1.11 µs) | 674 ns (±24 ns, least 635 ns) | ? | 50 ns (±1 ns, least 49 ns) | 24 ns (±1 ns, least 23 ns) | 643 B | 48.8 MB | the engine's own heap; the Normal program stands in |
| Node (JIT) | Ceil.source | 1.10 µs (±20 ns, least 1.08 µs) | 668 ns (±19 ns, least 646 ns) | ? | 22 ns (±0 ns, least 21 ns) | 6 ns (±1 ns, least 6 ns) | 643 B | 56.0 MB | the engine's own heap; the Normal program stands in |

## What Wax's checks cost (Purpose)

D58 asks for the cost of Wax's checks to be measured, not guessed. Each row runs a Normal program on a build of the VM with one kind of check left out. Those builds exist only for this table: a script never runs without its checks (D17).

| Benchmark | With every check | Without the-float-check |
|---|---|---|
| `fib(32)`, recursive | 31.94 ms | 31.23 ms (-2.2%) |
| n-body, 100,000 steps | 53.11 ms | 48.26 ms (-9.1%) |
| spectral-norm, size 200 | 18.20 ms | 16.61 ms (-8.7%) |
| fannkuch-redux, 9 | 98.46 ms | 96.89 ms (-1.6%) |
| word count, 500,000 words | 24.36 ms | 24.23 ms (-0.5%) |
| text building, 20,000 joins | 341.65 µs | 330.31 µs (-3.3%) |
| binary-trees, depth 14 | 101.76 ms | 100.69 ms (-1.1%) |

## The big number types, one operation at a time (Purpose)

The fixed set of the big-number speed job: each type's operations on numbers of each size, over and over, with the same programs in Wax (`bench/programs/bignum.TYPE.wax`), in Python (`bignum.TYPE.py`, with `int`, or `decimal` set to decimal128's rules for `Decimal` and with room for every digit for `HugeDecimal`) and, for `HugeInt`, in `gmpy2` for reference. Sizes are in digits; a `Decimal` holds 34 at most. Python is the bar; `gmpy2` has no target.

| Type | Operation | Digits | Wax mean | Wax least | Python mean | Python least | `gmpy2` mean | Wax's share of Python's time |
|---|---|---|---|---|---|---|---|---|
| `HugeInt` | adding | 18 | 85.54 ms | 85.27 ms | 46.42 ms | 45.75 ms | 59.23 ms | 184% |
| `HugeInt` | adding | 300 | 94.10 ms | 93.78 ms | 53.17 ms | 52.99 ms | 35.09 ms | 177% |
| `HugeInt` | adding | 3000 | 87.84 ms | 87.71 ms | 92.36 ms | 92.01 ms | 21.17 ms | 95% |
| `HugeInt` | multiplying | 18 | 89.66 ms | 89.18 ms | 82.57 ms | 82.19 ms | 78.49 ms | 109% |
| `HugeInt` | multiplying | 300 | 82.05 ms | 81.81 ms | 89.86 ms | 89.67 ms | 12.76 ms | 91% |
| `HugeInt` | multiplying | 3000 | 52.25 ms | 52.21 ms | 53.79 ms | 53.69 ms | 5.44 ms | 97% |
| `HugeInt` | dividing | 18 | 132.56 ms | 129.18 ms | 148.73 ms | 148.12 ms | 98.99 ms | 89% |
| `HugeInt` | dividing | 300 | 157.08 ms | 156.86 ms | 195.00 ms | 194.04 ms | 31.77 ms | 81% |
| `HugeInt` | dividing | 3000 | 126.70 ms | 126.52 ms | 129.31 ms | 129.10 ms | 12.24 ms | 98% |
| `HugeInt` | powers | 18 | 97.72 ms | 97.57 ms | 154.68 ms | 151.24 ms | 174.82 ms | 63% |
| `HugeInt` | powers | 300 | 38.96 ms | 38.42 ms | 38.28 ms | 37.91 ms | 13.11 ms | 102% |
| `HugeInt` | powers | 3000 | 20.45 ms | 20.41 ms | 16.56 ms | 16.50 ms | 2.27 ms | 124% |
| `HugeInt` | showing as text | 18 | 135.73 ms | 135.46 ms | 153.07 ms | 152.46 ms | 209.52 ms | 89% |
| `HugeInt` | showing as text | 300 | 139.60 ms | 139.29 ms | 114.54 ms | 114.34 ms | 69.44 ms | 122% |
| `HugeInt` | showing as text | 3000 | 86.84 ms | 86.75 ms | 125.91 ms | 125.75 ms | 15.44 ms | 69% |
| `Decimal` | adding | 6 | 61.57 ms | 61.31 ms | 62.17 ms | 60.75 ms | – | 99% |
| `Decimal` | adding | 34 | 63.76 ms | 63.56 ms | 65.34 ms | 64.41 ms | – | 98% |
| `Decimal` | multiplying | 6 | 30.71 ms | 30.51 ms | 34.98 ms | 34.71 ms | – | 88% |
| `Decimal` | multiplying | 34 | 54.24 ms | 53.88 ms | 49.52 ms | 48.86 ms | – | 110% |
| `Decimal` | dividing | 6 | 72.03 ms | 71.72 ms | 56.29 ms | 55.79 ms | – | 128% |
| `Decimal` | dividing | 34 | 93.60 ms | 89.00 ms | 114.20 ms | 112.61 ms | – | 82% |
| `Decimal` | powers | 6 | 78.13 ms | 77.76 ms | 102.74 ms | 102.21 ms | – | 76% |
| `Decimal` | powers | 34 | 193.51 ms | 193.06 ms | 179.93 ms | 179.43 ms | – | 108% |
| `Decimal` | showing as text | 6 | 37.30 ms | 37.08 ms | 42.40 ms | 41.18 ms | – | 88% |
| `Decimal` | showing as text | 34 | 66.56 ms | 66.06 ms | 68.55 ms | 68.28 ms | – | 97% |
| `HugeDecimal` | adding | 18 | 104.28 ms | 104.06 ms | 120.75 ms | 118.10 ms | – | 86% |
| `HugeDecimal` | adding | 300 | 106.02 ms | 105.53 ms | 94.53 ms | 94.06 ms | – | 112% |
| `HugeDecimal` | adding | 3000 | 90.39 ms | 90.25 ms | 68.93 ms | 68.83 ms | – | 131% |
| `HugeDecimal` | multiplying | 18 | 88.82 ms | 88.28 ms | 120.01 ms | 119.35 ms | – | 74% |
| `HugeDecimal` | multiplying | 300 | 83.72 ms | 83.13 ms | 98.58 ms | 98.51 ms | – | 85% |
| `HugeDecimal` | multiplying | 3000 | 52.26 ms | 52.22 ms | 149.06 ms | 148.87 ms | – | 35% |
| `HugeDecimal` | dividing | 18 | 294.56 ms | 292.86 ms | 355.95 ms | 345.72 ms | – | 83% |
| `HugeDecimal` | dividing | 300 | 189.14 ms | 188.19 ms | 1082.51 ms | 1066.60 ms | – | 17% |
| `HugeDecimal` | dividing | 3000 | 129.08 ms | 128.79 ms | 1153.55 ms | 1150.86 ms | – | 11% |
| `HugeDecimal` | powers | 18 | 103.76 ms | 103.11 ms | 347.35 ms | 345.12 ms | – | 30% |
| `HugeDecimal` | powers | 300 | 46.68 ms | 46.42 ms | 73.32 ms | 72.90 ms | – | 64% |
| `HugeDecimal` | powers | 3000 | 23.64 ms | 23.58 ms | 51.21 ms | 51.01 ms | – | 46% |
| `HugeDecimal` | showing as text | 18 | 201.04 ms | 200.01 ms | 201.30 ms | 200.25 ms | – | 100% |
| `HugeDecimal` | showing as text | 300 | 135.11 ms | 134.08 ms | 37.91 ms | 37.82 ms | – | 356% |
| `HugeDecimal` | showing as text | 3000 | 78.47 ms | 78.42 ms | 4.01 ms | 3.99 ms | – | 1958% |

## The big number types against Python (D155, D159), Normal

Python's built-ins are the bar: `int` for `HugeInt`, and `decimal` for `Decimal` (set to decimal128's rules) and `HugeDecimal` (with room for every digit, so it's exact). `gmpy2`, Python's binding to GMP, is shown for reference, with no target; it has no decimal type, so it runs the `HugeInt` programs only. The `Float` row shows what exactness costs.

| Program | Wax mean | Wax deviation | Wax least | Wax peak memory | Python mean | Python least | `gmpy2` mean |
|---|---|---|---|---|---|---|---|
| `HugeInt`: 3000 factorial, 9,131 digits | 1.32 ms | 6.65 µs | 1.31 ms | 3.8 MB | 1.56 ms | 1.55 ms | 299.56 µs |
| `HugeInt`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.36 ms | 4.28 µs | 1.36 ms | 3.5 MB | 1.51 ms | 1.50 ms | 1.09 ms |
| `Decimal`: 1,000,000 prices summed with tax, then split three ways | 116.71 ms | 472.06 µs | 115.94 ms | 3.2 MB | 163.05 ms | 162.19 ms | – |
| `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 65.88 ms | 120.26 µs | 65.61 ms | 3.2 MB | 79.88 ms | 79.28 ms | – |
| `HugeDecimal`: 2,000 years of exact 5% interest, 4,048 digits | 398.63 µs | 1.79 µs | 395.50 µs | 3.5 MB | 908.13 µs | 892.58 µs | – |
| `HugeDecimal`: the money sums, kept exactly | 78.91 ms | 2.04 ms | 74.76 ms | 3.2 MB | 161.51 ms | 161.00 ms | – |
| the money sums in `Float`s, as a yardstick | 10.41 ms | 143.32 µs | 10.17 ms | 3.0 MB | – | – | – |

## Door calls through C (D136, D152), Purpose

A loop calling a host door 1,000,000 times, each call handing it two integers it multiplies and adds to a total; the time is the best of seven runs, divided by the calls. Wax's door is written in C, through Wax's C API (`crates/wax-c/tests/api_test.c`), and in Rust, which the C API aims to match. `LuaJIT`'s is a C function registered with its C API, reading its numbers with `luaL_checkinteger`, as Wax's door checks their kinds (`bench/drivers/doors.luajit.c`). Luau's C library isn't installed here, so it has no row.

| Engine | Door written in | Each call | Notes |
|---|---|---|---|
| Wax | C | 11 ns | |
| Wax | Rust | 9 ns | |
| LuaJIT `-joff` | C | 7 ns | |
| LuaJIT (JIT) | C | 7 ns | |
