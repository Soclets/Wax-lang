# Wax's benchmark results

Written by `wax-bench report` (see `bench/run.sh`). The benchmarks are D57's, run by D58's rules: every benchmark in every kind, every number saying its kind, and every answer checked before its time counts.

## Setup

- **Machine:** Apple M5, 10 cores, 24 GB.
- **System:** macOS 27.2.1 (27.2.0).
- **Wax:** this repository, built by `rustc 1.96.1 (31fca3adb 2026-06-26)`, release profile (optimised, link-time optimisation, one code unit).
- **Luau:** `0.736.0`, its interpreter, with native code generation off (the default of the `luau` command).
- **LuaJIT:** `LuaJIT 2.1.1787165859 -- Copyright (C) 2005-2026 Mike Pall. https://luajit.org/`, with `-joff` (its interpreter alone, a bar for goal 1 by D142) and without (its JIT on, for reference). It runs the Luau programs as they are, which are plain Lua.
- **Node:** `v24.16.0`, with `--jitless` (only Ignition, V8's bytecode interpreter) and without (V8's JITs on).
- **Java:** `openjdk version "26.0.2.1" 2026-08-18`, with `-Xint` (HotSpot's bytecode interpreter alone) and without (its JITs on, warmed up 30 times), for reference. Each program is compiled by `javac` first, outside its timing.
- **Python:** `Python 3.14.7`, with `gmpy2` `2.3.2` (on GMP), in `target/bench-python`, which `bench/run.sh` makes; Python's `decimal` is on libmpdec `4.0.1`.
- **How busy the machine was** (load averages over 1, 5 and 15 minutes): `{ 2.77 2.32 2.80 }` before, `{ 2.78 2.65 2.81 }` after. Other sessions were working on this machine during the run.
- **Runs:** each row is one process; `run` is called once (the first run), twice more to warm up, then 10 times, timed. The warmed-up Node and Java rows warm up 30 times instead; the from-cold Node row not at all.
- **Peak memory** is the whole process's, as the system reports it. **Load** is how long loading the script takes: inside the process for Wax (cold, then warm, when Wax reuses what it compiled for the same text), and as a whole process that starts, loads and stops for every engine.
- **Kinds:** Purpose isolates one thing; Normal is written plainly; Ceil is tuned. `Ceil.source` runs the tuned program on the usual build. `Ceil.machine` builds Wax's VM for this exact CPU, `Ceil.program` builds it with a profile of the benchmarks' own run, and `Ceil.machine.program` does both; a script is never compiled for a CPU (D46), so those apply to the VM. Luau, LuaJIT, Node and Java are the installed builds in every kind.

## D57's goals, judged Normal against Normal (D58)

| Goal | Benchmark | Wax | Against | Verdict |
|---|---|---|---|---|
| 1. Faster than Luau's interpreter | `fib(32)`, recursive | 30.56 ms | 71.27 ms | **met**: Wax takes 43% of its time |
| 1. Faster than Luau's interpreter | n-body, 100,000 steps | 64.78 ms | 69.17 ms | **met**: Wax takes 94% of its time |
| 1. Faster than Luau's interpreter | spectral-norm, size 200 | 17.85 ms | 27.23 ms | **met**: Wax takes 66% of its time |
| 1. Faster than Luau's interpreter | fannkuch-redux, 9 | 102.96 ms | 210.04 ms | **met**: Wax takes 49% of its time |
| 1. Faster than Luau's interpreter | word count, 500,000 words | 26.42 ms | 30.12 ms | **met**: Wax takes 88% of its time |
| 1. Faster than Luau's interpreter | text building, 20,000 joins | 336.59 µs | 159.98 ms | **met**: Wax takes 0.2% of its time |
| 1. Faster than Luau's interpreter | binary-trees, depth 14 | 100.37 ms | 131.22 ms | **met**: Wax takes 76% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.16 ms | 3.70 ms | **met**: Wax takes 58% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, resuming each | 20 ns | 35 ns | **met**: Wax takes 57% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from the same text | 153 ns | 180 ns | **met**: Wax takes 85% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from a text of its own | 4.46 µs | 4.85 µs | **met**: Wax takes 92% of its time |
| 1. Faster than LuaJIT's interpreter | `fib(32)`, recursive | 30.56 ms | 33.68 ms | **met**: Wax takes 91% of its time |
| 1. Faster than LuaJIT's interpreter | n-body, 100,000 steps | 64.78 ms | 71.71 ms | **met**: Wax takes 90% of its time |
| 1. Faster than LuaJIT's interpreter | spectral-norm, size 200 | 17.85 ms | 46.26 ms | **met**: Wax takes 39% of its time |
| 1. Faster than LuaJIT's interpreter | fannkuch-redux, 9 | 102.96 ms | 147.22 ms | **met**: Wax takes 70% of its time |
| 1. Faster than LuaJIT's interpreter | word count, 500,000 words | 26.42 ms | 31.11 ms | **met**: Wax takes 85% of its time |
| 1. Faster than LuaJIT's interpreter | text building, 20,000 joins | 336.59 µs | 41.85 ms | **met**: Wax takes 0.8% of its time |
| 1. Faster than LuaJIT's interpreter | binary-trees, depth 14 | 100.37 ms | 127.57 ms | **met**: Wax takes 79% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.16 ms | 2.89 ms | **met**: Wax takes 75% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, resuming each | 20 ns | 27 ns | **met**: Wax takes 74% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from the same text | 153 ns | 179 ns | **met**: Wax takes 86% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from a text of its own | 4.46 µs | 1.77 µs | for reference, no target (D150) |
| D171, D176. Within twice LuaJIT loading its own bytecode | patrolling scripts, loading each from a compiled file of its own | 529 ns | 279 ns | **met**: Wax takes 190% of its time |
| D176. Loading the same compiled file again | patrolling scripts, each loaded from one `.waxc` file, reusing what was verified | 134 ns | | for reference, no target |
| D171. Checking a `.waxc` file's signature, once per file | patrolling scripts, loading each signed file of its own, signature checked | 39.71 µs | | for reference, no target |
| D152. A door call through C as fast as a Rust door | 1,000,000 door calls from a loop | 15 ns | a Rust door: 8 ns; LuaJIT's C API: 7 ns | an aim, no target: 1.8× a Rust door's time |
| D155. Faster than Python's built-ins | `HugeWhole`: 3000 factorial, 9,131 digits | 1.36 ms | 1.56 ms | **met**: Wax takes 87% of its time |
| D155. Faster than Python's built-ins | `HugeWhole`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.39 ms | 1.53 ms | **met**: Wax takes 91% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 prices summed with tax, then split three ways | 113.47 ms | 163.29 ms | **met**: Wax takes 69% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 70.14 ms | 82.04 ms | **met**: Wax takes 85% of its time |
| D155. Faster than Python's built-ins | `HugeDecimal`: 2,000 years of exact 5% interest, 4,048 digits | 438.11 µs | 903.98 µs | **met**: Wax takes 48% of its time |
| D155. Faster than Python's built-ins | `HugeDecimal`: the money sums, kept exactly | 93.30 ms | 160.19 ms | **met**: Wax takes 58% of its time |
| 2. Faster than V8 `--jitless` | `fib(32)`, recursive | 30.56 ms | 94.03 ms | **met**: Wax takes 33% of its time |
| 2. Faster than V8 `--jitless` | n-body, 100,000 steps | 64.78 ms | 175.75 ms | **met**: Wax takes 37% of its time |
| 2. Within twice V8 `--jitless` | word count, 500,000 words | 26.42 ms | 50.49 ms | **met**: Wax takes 52% of its time |
| 2. Within twice V8 `--jitless` | text building, 20,000 joins | 336.59 µs | 497.88 µs | **met**: Wax takes 68% of its time |
| 6. Pausing costs about as much as a call | patrolling scripts | resume 20 ns | host call 41 ns | **met** |
| 5. Thousands of scripts, each costing kilobytes | patrolling scripts | 512 B each, counted | | **met** |

Goal 3, full V8 with its JITs, has no target, nor has LuaJIT with its JIT (D142): their rows are in every table for reference. Loading a script from a text of its own is judged against Luau's interpreter alone, with LuaJIT's shown beside it (D150). Goal 7 holds for every number here: every check was on, except in the table that measures what the checks cost.

## Java's interpreter, for reference, Normal against Normal

HotSpot's bytecode interpreter alone (`java -Xint`), each program compiled by `javac` before it runs, with Luau's interpreter beside it. No goal is set against Java; these are measured only.

| Benchmark | Wax | Java `-Xint` | Luau (interpreter) | Wax's share of Java's time |
|---|---|---|---|---|
| `fib(32)`, recursive | 30.56 ms | 90.20 ms | 71.27 ms | 34% |
| n-body, 100,000 steps | 64.78 ms | 61.88 ms | 69.17 ms | 105% |
| spectral-norm, size 200 | 17.85 ms | 26.08 ms | 27.23 ms | 68% |
| fannkuch-redux, 9 | 102.96 ms | 124.78 ms | 210.04 ms | 83% |
| word count, 500,000 words | 26.42 ms | 801.89 ms | 30.12 ms | 3.3% |
| text building, 20,000 joins | 336.59 µs | 113.46 ms | 159.98 ms | 0.3% |
| binary-trees, depth 14 | 100.37 ms | 158.57 ms | 131.22 ms | 63% |

## `fib(32)`, recursive

Tests: calls. Purpose isolates calls alone: a procedure calling itself 1,000 deep, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 109.46 ms | 1.75 ms | 106.61 ms | 131.05 ms | 3.0 MB | 377 B | 785.00 µs cold, 17.79 µs warm; 2.66 ms as a whole process | 32.0 KB counted by Wax; 176 B compiled |
| Luau (interpreter) | Purpose | 194.25 ms | 187.09 µs | 193.97 ms | 194.45 ms | 4.8 MB | 339 B | 5.12 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 90.43 ms | 1.47 ms | 87.69 ms | 90.00 ms | 1.9 MB | 339 B | 2.40 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 43.94 ms | 400.37 µs | 43.52 ms | 45.82 ms | 2.3 MB | 339 B | 2.39 ms as a whole process |  |
| Node `--jitless` | Purpose | 324.78 ms | 3.63 ms | 317.72 ms | 318.43 ms | 43.6 MB | 362 B | 18.74 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 120.68 ms | 281.66 µs | 120.08 ms | 124.91 ms | 49.5 MB | 362 B | 18.61 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 120.56 ms | 232.96 µs | 120.24 ms | 120.56 ms | 49.3 MB | 362 B | 18.76 ms as a whole process |  |
| Java `-Xint` | Purpose | 201.68 ms | 717.33 µs | 200.20 ms | 202.48 ms | 38.7 MB | 373 B | 17.31 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 42.32 ms | 182.61 µs | 42.10 ms | 43.23 ms | 42.1 MB | 373 B | 17.75 ms as a whole process |  |
| Wax | Normal | 30.56 ms | 265.64 µs | 30.12 ms | 30.70 ms | 2.9 MB | 169 B | 84.46 µs cold, 791 ns warm; 2.56 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled |
| Luau (interpreter) | Normal | 71.27 ms | 223.15 µs | 70.92 ms | 73.14 ms | 4.8 MB | 143 B | 5.02 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 33.68 ms | 276.30 µs | 33.49 ms | 33.36 ms | 1.9 MB | 143 B | 2.42 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 7.09 ms | 22.76 µs | 7.06 ms | 7.33 ms | 2.2 MB | 143 B | 2.38 ms as a whole process |  |
| Node `--jitless` | Normal | 94.03 ms | 422.25 µs | 93.42 ms | 93.31 ms | 43.4 MB | 137 B | 18.90 ms as a whole process |  |
| Node (JIT), from cold | Normal | 9.86 ms | 710.63 µs | 9.34 ms | 11.80 ms | 48.8 MB | 137 B | 18.98 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 9.40 ms | 42.16 µs | 9.35 ms | 11.66 ms | 48.7 MB | 137 B | 19.00 ms as a whole process |  |
| Java `-Xint` | Normal | 90.20 ms | 405.42 µs | 89.53 ms | 87.93 ms | 38.4 MB | 153 B | 17.32 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 2.89 ms | 102.85 µs | 2.81 ms | 3.24 ms | 42.0 MB | 153 B | 17.75 ms as a whole process |  |
| Wax | Ceil.source | 30.28 ms | 387.03 µs | 29.55 ms | 29.71 ms | 2.9 MB | 169 B | 90.38 µs cold, 834 ns warm; 2.51 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 32.45 ms | 271.60 µs | 32.01 ms | 60.40 ms | 2.9 MB | 169 B | 1.13 ms cold, 916 ns warm; 2.53 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.program | 31.56 ms | 440.32 µs | 31.01 ms | 57.80 ms | 2.6 MB | 169 B | 695.42 µs cold, 458 ns warm; 2.61 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 28.66 ms | 556.89 µs | 27.50 ms | 42.39 ms | 2.7 MB | 169 B | 765.33 µs cold, 458 ns warm; 2.61 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 71.62 ms | 269.04 µs | 71.24 ms | 72.01 ms | 4.9 MB | 143 B | 5.09 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 33.55 ms | 121.42 µs | 33.37 ms | 33.70 ms | 1.9 MB | 143 B | 2.37 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 7.38 ms | 51.88 µs | 7.33 ms | 7.48 ms | 2.2 MB | 143 B | 2.33 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 95.04 ms | 429.90 µs | 94.19 ms | 95.17 ms | 43.5 MB | 137 B | 18.67 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 9.53 ms | 164.95 µs | 9.35 ms | 9.74 ms | 48.8 MB | 137 B | 18.55 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 10.20 ms | 520.80 µs | 9.72 ms | 11.88 ms | 48.7 MB | 137 B | 18.47 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 92.04 ms | 452.04 µs | 91.55 ms | 91.99 ms | 38.4 MB | 153 B | 16.96 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 2.92 ms | 59.59 µs | 2.88 ms | 3.19 ms | 42.0 MB | 153 B | 17.71 ms as a whole process | the Normal program stands in |

## n-body, 100,000 steps

Tests: float maths, records. Purpose isolates float maths on one record's fields, 5,000,000 times, with nothing called or allocated.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 47.85 ms | 570.98 µs | 47.17 ms | 53.90 ms | 2.9 MB | 532 B | 112.08 µs cold, 875 ns warm; 2.40 ms as a whole process | 512 B counted by Wax; 232 B compiled |
| Luau (interpreter) | Purpose | 91.70 ms | 469.74 µs | 91.25 ms | 91.20 ms | 4.8 MB | 433 B | 5.08 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 76.65 ms | 456.54 µs | 75.73 ms | 76.34 ms | 1.9 MB | 433 B | 2.44 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 6.59 ms | 94.47 µs | 6.44 ms | 6.56 ms | 2.1 MB | 433 B | 2.40 ms as a whole process |  |
| Node `--jitless` | Purpose | 243.83 ms | 1.50 ms | 241.62 ms | 242.71 ms | 46.6 MB | 460 B | 18.31 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 18.30 ms | 110.84 µs | 18.15 ms | 18.57 ms | 50.7 MB | 460 B | 18.73 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 18.21 ms | 134.51 µs | 18.04 ms | 18.31 ms | 50.5 MB | 460 B | 18.48 ms as a whole process |  |
| Java `-Xint` | Purpose | 96.70 ms | 1.08 ms | 95.64 ms | 96.13 ms | 38.5 MB | 522 B | 16.96 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 5.87 ms | 70.40 µs | 5.81 ms | 15.83 ms | 42.1 MB | 522 B | 17.54 ms as a whole process |  |
| Wax | Normal | 64.78 ms | 565.54 µs | 63.77 ms | 65.23 ms | 3.5 MB | 3.4 KB | 311.71 µs cold, 958 ns warm; 2.88 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Luau (interpreter) | Normal | 69.17 ms | 117.00 µs | 68.94 ms | 69.33 ms | 4.8 MB | 3.0 KB | 5.19 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 71.71 ms | 499.37 µs | 71.02 ms | 70.58 ms | 1.9 MB | 3.0 KB | 2.46 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 5.20 ms | 22.53 µs | 5.17 ms | 5.40 ms | 2.2 MB | 3.0 KB | 2.24 ms as a whole process |  |
| Node `--jitless` | Normal | 175.75 ms | 3.63 ms | 171.60 ms | 179.68 ms | 48.3 MB | 3.1 KB | 19.03 ms as a whole process |  |
| Node (JIT), from cold | Normal | 3.86 ms | 27.77 µs | 3.82 ms | 5.75 ms | 52.1 MB | 3.1 KB | 18.69 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 3.85 ms | 17.00 µs | 3.83 ms | 5.64 ms | 52.1 MB | 3.1 KB | 18.76 ms as a whole process |  |
| Java `-Xint` | Normal | 61.88 ms | 876.54 µs | 60.91 ms | 66.91 ms | 38.5 MB | 3.4 KB | 17.07 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 3.46 ms | 56.80 µs | 3.39 ms | 7.55 ms | 43.6 MB | 3.4 KB | 17.57 ms as a whole process |  |
| Wax | Ceil.source | 55.60 ms | 629.30 µs | 54.90 ms | 56.87 ms | 3.4 MB | 3.4 KB | 256.21 µs cold, 875 ns warm; 2.76 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.machine | 55.99 ms | 642.87 µs | 54.33 ms | 56.30 ms | 3.5 MB | 3.4 KB | 298.08 µs cold, 333 ns warm; 2.86 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.program | 46.47 ms | 316.06 µs | 45.72 ms | 46.31 ms | 3.1 MB | 3.4 KB | 277.50 µs cold, 250 ns warm; 2.80 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.machine.program | 45.71 ms | 418.75 µs | 45.20 ms | 46.10 ms | 3.2 MB | 3.4 KB | 301.88 µs cold, 292 ns warm; 2.65 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Luau (interpreter) | Ceil.source | 69.52 ms | 189.87 µs | 69.28 ms | 69.50 ms | 4.8 MB | 3.0 KB | 5.21 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 71.36 ms | 307.40 µs | 70.97 ms | 70.82 ms | 1.9 MB | 3.0 KB | 2.50 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 5.20 ms | 21.76 µs | 5.17 ms | 5.36 ms | 2.2 MB | 3.0 KB | 2.46 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 177.86 ms | 3.61 ms | 173.78 ms | 181.80 ms | 48.3 MB | 3.1 KB | 18.80 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 3.85 ms | 18.20 µs | 3.83 ms | 5.64 ms | 52.1 MB | 3.1 KB | 18.49 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 3.86 ms | 15.96 µs | 3.83 ms | 5.69 ms | 52.0 MB | 3.1 KB | 18.68 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 62.76 ms | 613.87 µs | 61.96 ms | 65.17 ms | 38.5 MB | 3.4 KB | 16.98 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 3.47 ms | 52.11 µs | 3.41 ms | 7.64 ms | 43.7 MB | 3.4 KB | 17.82 ms as a whole process | the Normal program stands in |

## spectral-norm, size 200

Tests: loops, arrays, floats. Purpose isolates a loop over a list of 1,000 floats, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 55.13 ms | 2.99 ms | 50.00 ms | 59.21 ms | 3.1 MB | 393 B | 108.50 µs cold, 833 ns warm; 2.62 ms as a whole process | 8.5 KB counted by Wax; 224 B compiled |
| Luau (interpreter) | Purpose | 45.38 ms | 246.86 µs | 45.05 ms | 44.85 ms | 4.8 MB | 366 B | 5.07 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 76.85 ms | 78.93 µs | 76.71 ms | 76.69 ms | 2.0 MB | 366 B | 2.45 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 22.27 ms | 83.03 µs | 22.13 ms | 22.57 ms | 2.2 MB | 366 B | 2.39 ms as a whole process |  |
| Node `--jitless` | Purpose | 377.31 ms | 4.86 ms | 372.97 ms | 381.93 ms | 48.7 MB | 398 B | 18.92 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 34.24 ms | 36.58 ms | 15.60 ms | 20.30 ms | 52.9 MB | 398 B | 18.38 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 14.31 ms | 42.97 µs | 14.27 ms | 21.48 ms | 55.3 MB | 398 B | 19.04 ms as a whole process |  |
| Java `-Xint` | Purpose | 75.21 ms | 1.22 ms | 74.00 ms | 75.72 ms | 38.6 MB | 426 B | 17.25 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 9.38 ms | 81.12 µs | 9.29 ms | 12.25 ms | 42.4 MB | 426 B | 17.74 ms as a whole process |  |
| Wax | Normal | 17.85 ms | 296.12 µs | 17.35 ms | 18.20 ms | 3.2 MB | 1.2 KB | 154.62 µs cold, 792 ns warm; 2.70 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled |
| Luau (interpreter) | Normal | 27.23 ms | 465.79 µs | 26.79 ms | 26.86 ms | 4.8 MB | 981 B | 5.22 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 46.26 ms | 823.21 µs | 45.14 ms | 46.35 ms | 2.0 MB | 981 B | 2.41 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 1.57 ms | 66.69 µs | 1.51 ms | 1.66 ms | 2.3 MB | 981 B | 2.40 ms as a whole process |  |
| Node `--jitless` | Normal | 64.17 ms | 198.75 µs | 63.91 ms | 65.06 ms | 48.5 MB | 1.0 KB | 18.97 ms as a whole process |  |
| Node (JIT), from cold | Normal | 1.62 ms | 262.36 µs | 1.46 ms | 3.34 ms | 53.0 MB | 1.0 KB | 18.19 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 1.66 ms | 25.19 µs | 1.63 ms | 3.13 ms | 52.9 MB | 1.0 KB | 18.72 ms as a whole process |  |
| Java `-Xint` | Normal | 26.08 ms | 244.45 µs | 25.78 ms | 26.40 ms | 39.3 MB | 1.1 KB | 17.14 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 678.29 µs | 52.43 µs | 654.38 µs | 4.40 ms | 44.6 MB | 1.1 KB | 17.82 ms as a whole process |  |
| Wax | Ceil.source | 18.62 ms | 104.50 µs | 18.51 ms | 18.87 ms | 3.2 MB | 1.2 KB | 167.12 µs cold, 875 ns warm; 2.70 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 18.99 ms | 222.75 µs | 18.68 ms | 18.84 ms | 3.2 MB | 1.2 KB | 151.17 µs cold, 250 ns warm; 2.43 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.program | 17.27 ms | 127.80 µs | 17.10 ms | 17.23 ms | 2.9 MB | 1.2 KB | 138.12 µs cold, 250 ns warm; 2.66 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 17.85 ms | 60.05 µs | 17.79 ms | 17.94 ms | 2.9 MB | 1.2 KB | 131.33 µs cold, 166 ns warm; 2.58 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 27.11 ms | 254.70 µs | 26.79 ms | 26.96 ms | 4.8 MB | 981 B | 5.01 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 43.91 ms | 780.90 µs | 43.03 ms | 44.99 ms | 2.0 MB | 981 B | 2.42 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.53 ms | 28.16 µs | 1.50 ms | 1.68 ms | 2.3 MB | 981 B | 2.42 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 64.69 ms | 474.18 µs | 64.33 ms | 64.42 ms | 48.4 MB | 1.0 KB | 18.45 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 1.62 ms | 219.39 µs | 1.49 ms | 3.59 ms | 53.0 MB | 1.0 KB | 19.06 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 1.61 ms | 15.18 µs | 1.59 ms | 3.24 ms | 53.0 MB | 1.0 KB | 19.29 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 26.07 ms | 197.63 µs | 25.79 ms | 27.04 ms | 39.2 MB | 1.1 KB | 17.06 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 678.62 µs | 48.65 µs | 653.46 µs | 4.48 ms | 44.6 MB | 1.1 KB | 17.90 ms as a whole process | the Normal program stands in |

## fannkuch-redux, 9

Tests: array shuffling, `Whole` maths. Purpose isolates reversing a list of 16 whole numbers in place, 1,000,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 85.40 ms | 641.35 µs | 84.44 ms | 83.61 ms | 3.0 MB | 596 B | 105.62 µs cold, 875 ns warm; 2.57 ms as a whole process | 688 B counted by Wax; 288 B compiled |
| Luau (interpreter) | Purpose | 88.10 ms | 942.86 µs | 87.15 ms | 89.27 ms | 4.8 MB | 523 B | 5.08 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 52.42 ms | 377.20 µs | 51.86 ms | 51.46 ms | 1.9 MB | 523 B | 2.35 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 6.19 ms | 101.99 µs | 6.10 ms | 6.17 ms | 2.2 MB | 523 B | 2.41 ms as a whole process |  |
| Node `--jitless` | Purpose | 146.36 ms | 974.43 µs | 144.84 ms | 149.20 ms | 43.5 MB | 568 B | 18.36 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 3.66 ms | 35.94 µs | 3.61 ms | 4.73 ms | 49.4 MB | 568 B | 18.71 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 3.65 ms | 26.99 µs | 3.61 ms | 4.43 ms | 49.5 MB | 568 B | 18.60 ms as a whole process |  |
| Java `-Xint` | Purpose | 84.89 ms | 368.45 µs | 84.27 ms | 84.40 ms | 38.5 MB | 578 B | 17.23 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 3.44 ms | 58.39 µs | 3.38 ms | 5.73 ms | 42.1 MB | 578 B | 17.52 ms as a whole process |  |
| Wax | Normal | 102.96 ms | 213.90 µs | 102.70 ms | 102.86 ms | 3.2 MB | 1.8 KB | 187.21 µs cold, 1.04 µs warm; 2.65 ms as a whole process | 984 B counted by Wax; 688 B compiled |
| Luau (interpreter) | Normal | 210.04 ms | 2.08 ms | 204.14 ms | 211.93 ms | 4.8 MB | 1.7 KB | 5.03 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 147.22 ms | 295.16 µs | 146.81 ms | 145.15 ms | 2.0 MB | 1.7 KB | 2.31 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 48.24 ms | 358.29 µs | 47.72 ms | 48.70 ms | 2.3 MB | 1.7 KB | 2.40 ms as a whole process |  |
| Node `--jitless` | Normal | 152.23 ms | 322.51 µs | 151.69 ms | 154.16 ms | 45.5 MB | 1.7 KB | 19.06 ms as a whole process |  |
| Node (JIT), from cold | Normal | 14.04 ms | 64.20 µs | 13.92 ms | 15.57 ms | 52.2 MB | 1.7 KB | 18.55 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 14.23 ms | 155.06 µs | 13.96 ms | 15.71 ms | 52.1 MB | 1.7 KB | 19.64 ms as a whole process |  |
| Java `-Xint` | Normal | 124.78 ms | 372.80 µs | 124.17 ms | 127.49 ms | 51.1 MB | 1.7 KB | 16.95 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 12.57 ms | 149.45 µs | 12.30 ms | 17.70 ms | 75.1 MB | 1.7 KB | 17.75 ms as a whole process |  |
| Wax | Ceil.source | 102.09 ms | 103.35 µs | 101.99 ms | 102.73 ms | 3.2 MB | 1.8 KB | 172.92 µs cold, 834 ns warm; 2.72 ms as a whole process | 984 B counted by Wax; 688 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 104.42 ms | 112.74 µs | 104.21 ms | 104.84 ms | 3.2 MB | 1.8 KB | 155.83 µs cold, 291 ns warm; 2.73 ms as a whole process | 984 B counted by Wax; 688 B compiled; the Normal program stands in |
| Wax | Ceil.program | 98.50 ms | 223.10 µs | 98.06 ms | 98.82 ms | 2.9 MB | 1.8 KB | 124.54 µs cold, 167 ns warm; 2.55 ms as a whole process | 984 B counted by Wax; 688 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 99.78 ms | 151.64 µs | 99.55 ms | 100.00 ms | 2.9 MB | 1.8 KB | 131.00 µs cold, 250 ns warm; 2.65 ms as a whole process | 984 B counted by Wax; 688 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 210.63 ms | 1.91 ms | 205.31 ms | 212.75 ms | 4.8 MB | 1.7 KB | 5.08 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 147.36 ms | 905.31 µs | 146.08 ms | 144.49 ms | 2.0 MB | 1.7 KB | 2.48 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 47.97 ms | 514.19 µs | 47.21 ms | 48.00 ms | 2.3 MB | 1.7 KB | 2.44 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 154.98 ms | 409.47 µs | 154.57 ms | 155.83 ms | 45.5 MB | 1.7 KB | 18.65 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 14.74 ms | 171.04 µs | 14.48 ms | 16.09 ms | 52.2 MB | 1.7 KB | 18.90 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 14.82 ms | 83.27 µs | 14.70 ms | 16.18 ms | 52.4 MB | 1.7 KB | 18.92 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 123.67 ms | 273.70 µs | 123.44 ms | 125.81 ms | 51.2 MB | 1.7 KB | 17.02 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 12.63 ms | 211.37 µs | 12.35 ms | 18.17 ms | 84.8 MB | 1.7 KB | 17.57 ms as a whole process | the Normal program stands in |

## word count, 500,000 words

Tests: `Dict` and `Text`. Purpose isolates looking up and counting 1,000 text keys in a `Dict`, 5,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 125.14 ms | 472.29 µs | 124.58 ms | 123.58 ms | 4.2 MB | 533 B | 124.58 µs cold, 1.00 µs warm; 2.61 ms as a whole process | 793.6 KB counted by Wax; 336 B compiled |
| Luau (interpreter) | Purpose | 62.69 ms | 883.46 µs | 62.08 ms | 62.62 ms | 4.9 MB | 540 B | 4.96 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 27.78 ms | 118.63 µs | 27.65 ms | 31.83 ms | 2.2 MB | 540 B | 2.43 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 4.97 ms | 29.96 µs | 4.94 ms | 5.31 ms | 2.4 MB | 540 B | 2.41 ms as a whole process |  |
| Node `--jitless` | Purpose | 239.24 ms | 806.45 µs | 238.05 ms | 243.28 ms | 48.8 MB | 514 B | 18.37 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 84.76 ms | 23.21 ms | 63.85 ms | 86.55 ms | 52.7 MB | 514 B | 18.52 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 67.02 ms | 346.84 µs | 66.62 ms | 89.77 ms | 52.7 MB | 514 B | 18.10 ms as a whole process |  |
| Java `-Xint` | Purpose | 1915.20 ms | 3.21 ms | 1907.36 ms | 1915.53 ms | 53.8 MB | 588 B | 17.14 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 35.37 ms | 547.16 µs | 34.48 ms | 62.94 ms | 156.8 MB | 588 B | 17.26 ms as a whole process |  |
| Wax | Normal | 26.42 ms | 84.48 µs | 26.28 ms | 26.51 ms | 4.2 MB | 538 B | 119.62 µs cold, 959 ns warm; 2.60 ms as a whole process | 625.5 KB counted by Wax; 296 B compiled |
| Luau (interpreter) | Normal | 30.12 ms | 546.40 µs | 29.58 ms | 29.93 ms | 6.0 MB | 478 B | 5.05 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 31.11 ms | 1.49 ms | 27.83 ms | 30.62 ms | 3.0 MB | 478 B | 2.35 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 12.78 ms | 690.44 µs | 11.55 ms | 12.86 ms | 3.4 MB | 478 B | 2.30 ms as a whole process |  |
| Node `--jitless` | Normal | 50.49 ms | 239.14 µs | 50.24 ms | 52.01 ms | 56.5 MB | 477 B | 18.57 ms as a whole process |  |
| Node (JIT), from cold | Normal | 34.77 ms | 200.92 µs | 34.50 ms | 35.61 ms | 62.6 MB | 477 B | 18.52 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 35.09 ms | 377.11 µs | 34.78 ms | 35.42 ms | 88.3 MB | 477 B | 18.71 ms as a whole process |  |
| Java `-Xint` | Normal | 801.89 ms | 3.46 ms | 797.65 ms | 809.87 ms | 54.1 MB | 527 B | 17.17 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 15.08 ms | 556.29 µs | 14.55 ms | 31.59 ms | 159.5 MB | 527 B | 17.75 ms as a whole process |  |
| Wax | Ceil.source | 26.29 ms | 51.67 µs | 26.18 ms | 26.34 ms | 4.2 MB | 538 B | 112.00 µs cold, 917 ns warm; 2.55 ms as a whole process | 625.5 KB counted by Wax; 296 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 27.31 ms | 115.46 µs | 27.11 ms | 27.51 ms | 4.2 MB | 538 B | 117.54 µs cold, 375 ns warm; 2.42 ms as a whole process | 625.5 KB counted by Wax; 296 B compiled; the Normal program stands in |
| Wax | Ceil.program | 23.50 ms | 69.13 µs | 23.41 ms | 23.75 ms | 3.9 MB | 538 B | 99.25 µs cold, 291 ns warm; 2.50 ms as a whole process | 625.5 KB counted by Wax; 296 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 23.73 ms | 98.76 µs | 23.57 ms | 23.91 ms | 4.1 MB | 538 B | 104.00 µs cold, 292 ns warm; 2.47 ms as a whole process | 625.5 KB counted by Wax; 296 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 29.81 ms | 110.97 µs | 29.63 ms | 29.74 ms | 6.0 MB | 478 B | 5.07 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 31.43 ms | 566.31 µs | 30.66 ms | 30.32 ms | 3.0 MB | 478 B | 2.40 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 12.41 ms | 678.40 µs | 11.21 ms | 11.40 ms | 3.4 MB | 478 B | 2.40 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 50.76 ms | 283.34 µs | 50.45 ms | 52.09 ms | 56.6 MB | 477 B | 18.53 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 34.95 ms | 270.01 µs | 34.54 ms | 35.35 ms | 62.7 MB | 477 B | 19.08 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 34.56 ms | 301.14 µs | 34.10 ms | 35.38 ms | 88.2 MB | 477 B | 18.82 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 797.72 ms | 2.67 ms | 794.08 ms | 806.68 ms | 54.2 MB | 527 B | 16.88 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 14.80 ms | 174.54 µs | 14.61 ms | 32.16 ms | 159.5 MB | 527 B | 17.66 ms as a whole process | the Normal program stands in |

## text building, 20,000 joins

Tests: joining text many times. Purpose isolates one text growing by two characters, 30,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 292.54 µs | 3.44 µs | 288.96 µs | 313.38 µs | 3.3 MB | 215 B | 79.21 µs cold, 875 ns warm; 2.65 ms as a whole process | 64.6 KB counted by Wax; 96 B compiled |
| Luau (interpreter) | Purpose | 142.60 ms | 330.50 µs | 142.05 ms | 144.63 ms | 9.7 MB | 195 B | 5.02 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 32.47 ms | 335.37 µs | 31.94 ms | 31.14 ms | 3.5 MB | 195 B | 2.37 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 20.55 ms | 233.80 µs | 20.37 ms | 20.95 ms | 3.8 MB | 195 B | 2.43 ms as a whole process |  |
| Node `--jitless` | Purpose | 377.48 µs | 142.45 µs | 251.67 µs | 1.02 ms | 52.7 MB | 223 B | 18.59 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 216.75 µs | 147.86 µs | 88.00 µs | 947.38 µs | 57.9 MB | 223 B | 18.80 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 175.87 µs | 167.68 µs | 63.12 µs | 899.29 µs | 58.6 MB | 223 B | 19.13 ms as a whole process |  |
| Java `-Xint` | Purpose | 100.94 ms | 363.31 µs | 100.07 ms | 122.09 ms | 398.9 MB | 234 B | 16.86 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 26.18 ms | 215.62 µs | 25.89 ms | 50.97 ms | 1 GB | 234 B | 17.68 ms as a whole process |  |
| Wax | Normal | 336.59 µs | 8.89 µs | 327.92 µs | 346.29 µs | 3.4 MB | 182 B | 85.67 µs cold, 958 ns warm; 2.51 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled |
| Luau (interpreter) | Normal | 159.98 ms | 258.88 µs | 159.61 ms | 162.39 ms | 11.4 MB | 138 B | 5.06 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 41.85 ms | 165.17 µs | 41.58 ms | 41.27 ms | 5.1 MB | 138 B | 2.24 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 19.19 ms | 101.31 µs | 19.06 ms | 19.87 ms | 5.2 MB | 138 B | 2.41 ms as a whole process |  |
| Node `--jitless` | Normal | 497.88 µs | 337.69 µs | 269.92 µs | 1.29 ms | 61.5 MB | 155 B | 18.01 ms as a whole process |  |
| Node (JIT), from cold | Normal | 490.67 µs | 468.18 µs | 126.67 µs | 1.42 ms | 65.2 MB | 155 B | 19.66 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 290.46 µs | 313.00 µs | 140.04 µs | 1.05 ms | 69.5 MB | 155 B | 18.63 ms as a whole process |  |
| Java `-Xint` | Normal | 113.46 ms | 228.57 µs | 113.07 ms | 134.61 ms | 399.3 MB | 169 B | 16.92 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 32.24 ms | 263.52 µs | 31.88 ms | 57.46 ms | 1 GB | 169 B | 17.70 ms as a whole process |  |
| Wax | Ceil.source | 330.42 µs | 2.46 µs | 326.96 µs | 352.29 µs | 3.4 MB | 182 B | 93.83 µs cold, 958 ns warm; 2.60 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 349.38 µs | 5.38 µs | 345.92 µs | 373.71 µs | 3.5 MB | 182 B | 80.33 µs cold, 417 ns warm; 2.51 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.program | 276.00 µs | 1.76 µs | 272.71 µs | 310.96 µs | 3.2 MB | 182 B | 65.17 µs cold, 250 ns warm; 2.46 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 274.55 µs | 2.28 µs | 272.29 µs | 295.96 µs | 3.2 MB | 182 B | 63.21 µs cold, 209 ns warm; 2.38 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 160.09 ms | 116.58 µs | 159.95 ms | 162.48 ms | 11.4 MB | 138 B | 4.90 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 41.32 ms | 301.08 µs | 40.97 ms | 40.78 ms | 5.2 MB | 138 B | 2.33 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 19.25 ms | 153.94 µs | 19.06 ms | 19.99 ms | 5.3 MB | 138 B | 2.45 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 509.28 µs | 334.89 µs | 284.83 µs | 1.05 ms | 61.7 MB | 155 B | 18.94 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 486.55 µs | 476.34 µs | 119.00 µs | 1.08 ms | 65.3 MB | 155 B | 18.16 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 272.17 µs | 320.41 µs | 123.00 µs | 1.03 ms | 69.4 MB | 155 B | 18.73 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 10.93 ms | 197.23 µs | 10.68 ms | 11.04 ms | 42.4 MB | 322 B | 17.00 ms as a whole process |  |
| Java (JIT), warmed up | Ceil.source | 108.78 µs | 66.11 µs | 80.04 µs | 1.49 ms | 53.8 MB | 322 B | 17.42 ms as a whole process |  |

## binary-trees, depth 14

Tests: making and dropping heap values (joined by D72). Purpose isolates making and dropping a tree 10 deep, 2,000 times, never reading it.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 71.25 ms | 1.02 ms | 69.39 ms | 72.37 ms | 3.1 MB | 519 B | 97.79 µs cold, 833 ns warm; 2.60 ms as a whole process | 65.9 KB counted by Wax; 216 B compiled |
| Luau (interpreter) | Purpose | 94.62 ms | 304.22 µs | 93.98 ms | 94.88 ms | 4.8 MB | 411 B | 5.03 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 117.79 ms | 673.46 µs | 116.53 ms | 117.47 ms | 2.6 MB | 411 B | 2.45 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 95.61 ms | 2.40 ms | 93.16 ms | 94.13 ms | 2.9 MB | 411 B | 2.39 ms as a whole process |  |
| Node `--jitless` | Purpose | 75.91 ms | 326.91 µs | 75.41 ms | 79.12 ms | 59.7 MB | 444 B | 19.29 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 10.39 ms | 298.70 µs | 10.10 ms | 12.87 ms | 65.9 MB | 444 B | 18.68 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 10.40 ms | 650.69 µs | 9.97 ms | 12.93 ms | 114.9 MB | 444 B | 18.33 ms as a whole process |  |
| Java `-Xint` | Purpose | 149.95 ms | 695.91 µs | 148.21 ms | 150.85 ms | 70.1 MB | 595 B | 16.96 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 10.14 ms | 175.91 µs | 9.97 ms | 14.94 ms | 401.8 MB | 595 B | 17.61 ms as a whole process |  |
| Wax | Normal | 100.37 ms | 483.56 µs | 99.83 ms | 102.00 ms | 8.0 MB | 956 B | 131.12 µs cold, 792 ns warm; 2.49 ms as a whole process | 4.0 MB counted by Wax; 592 B compiled |
| Luau (interpreter) | Normal | 131.22 ms | 1.61 ms | 128.85 ms | 129.15 ms | 42.4 MB | 799 B | 5.10 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 127.57 ms | 680.75 µs | 126.47 ms | 125.93 ms | 42.8 MB | 799 B | 2.47 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 79.98 ms | 959.92 µs | 78.72 ms | 80.32 ms | 44.5 MB | 799 B | 2.31 ms as a whole process |  |
| Node `--jitless` | Normal | 112.88 ms | 1.73 ms | 111.29 ms | 114.88 ms | 213.5 MB | 878 B | 18.59 ms as a whole process |  |
| Node (JIT), from cold | Normal | 14.11 ms | 907.55 µs | 13.10 ms | 17.33 ms | 129.6 MB | 878 B | 18.49 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 13.25 ms | 82.11 µs | 13.13 ms | 16.99 ms | 223.9 MB | 878 B | 18.47 ms as a whole process |  |
| Java `-Xint` | Normal | 158.57 ms | 625.74 µs | 157.96 ms | 163.07 ms | 86.9 MB | 1.0 KB | 16.98 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 9.66 ms | 256.52 µs | 9.48 ms | 16.76 ms | 518.3 MB | 1.0 KB | 17.45 ms as a whole process |  |
| Wax | Ceil.source | 99.15 ms | 530.95 µs | 98.45 ms | 101.22 ms | 8.0 MB | 956 B | 136.83 µs cold, 875 ns warm; 2.67 ms as a whole process | 4.0 MB counted by Wax; 592 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 100.23 ms | 402.41 µs | 99.64 ms | 100.69 ms | 8.0 MB | 956 B | 123.75 µs cold, 334 ns warm; 2.57 ms as a whole process | 4.0 MB counted by Wax; 592 B compiled; the Normal program stands in |
| Wax | Ceil.program | 90.62 ms | 678.34 µs | 89.81 ms | 91.96 ms | 7.8 MB | 956 B | 109.50 µs cold, 208 ns warm; 2.59 ms as a whole process | 4.0 MB counted by Wax; 592 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 94.61 ms | 1.09 ms | 93.41 ms | 96.36 ms | 7.8 MB | 956 B | 112.79 µs cold, 125 ns warm; 2.56 ms as a whole process | 4.0 MB counted by Wax; 592 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 133.25 ms | 1.36 ms | 131.09 ms | 132.74 ms | 43.7 MB | 799 B | 5.12 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 127.36 ms | 959.55 µs | 125.95 ms | 126.09 ms | 41.6 MB | 799 B | 2.41 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 82.15 ms | 917.09 µs | 81.23 ms | 81.93 ms | 44.4 MB | 799 B | 2.38 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 116.78 ms | 1.58 ms | 115.11 ms | 120.11 ms | 213.4 MB | 878 B | 18.88 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 14.12 ms | 874.43 µs | 13.26 ms | 16.99 ms | 129.8 MB | 878 B | 19.03 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 13.35 ms | 58.99 µs | 13.26 ms | 16.94 ms | 224.3 MB | 878 B | 18.66 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 161.51 ms | 426.02 µs | 160.80 ms | 164.90 ms | 86.9 MB | 1.0 KB | 17.04 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 9.62 ms | 227.29 µs | 9.43 ms | 16.83 ms | 518.7 MB | 1.0 KB | 17.44 ms as a whole process | the Normal program stands in |

## 1,000 patrolling scripts

Tests: loading, pausing, footprint. Each script is loaded from its own copy of the same text and paused in its patrol; then every one is resumed 100 times, and then a procedure of each is called 100 times. Purpose isolates pausing: one script, resumed 1000000 times. Each row is 10 whole processes. Loading is timed three ways: every script from a text of its own, so that nothing compiled is reused; every script from the same text, where Wax reuses what it compiled, and the other engines compile once and make each script from that; and every script from a compiled file of its own, a `.waxc` for Wax and `string.dump`'s bytecode, as `luajit -b` writes it, for LuaJIT (D171). Wax frees each script loaded from a text or a file of its own inside its timing, before loading the next.

| Engine | Kind | Load, each from its own text | Load, each from the same text | Load, each from a compiled file (D141) | Resume, each | Call, each | Memory, each script | Peak memory | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 58.95 µs (±10.02 µs, least 50.71 µs) | 14.69 µs (±2.00 µs, least 12.42 µs) | 10.18 µs (±8.25 µs, least 6.71 µs) | 19 ns (±0 ns, least 19 ns) | 41 ns (±0 ns, least 40 ns) | 512 B | 4.3 MB | counted by Wax |
| Luau (interpreter) | Purpose | 10.68 µs (±854 ns, least 9.46 µs) | 17.12 µs (±945 ns, least 15.71 µs) | ? | 40 ns (±1 ns, least 38 ns) | 21 ns (±1 ns, least 18 ns) | 3.0 KB | 4.9 MB | the engine's own heap |
| LuaJIT `-joff` | Purpose | 3.80 µs (±632 ns, least 3.00 µs) | 7.70 µs (±1.83 µs, least 5.00 µs) | 1.20 µs (±422 ns, least 1.00 µs) | 22 ns (±1 ns, least 20 ns) | 15 ns (±1 ns, least 13 ns) | 1.2 KB | 1.9 MB | the engine's own heap |
| LuaJIT (JIT) | Purpose | 3.60 µs (±699 ns, least 3.00 µs) | 6.70 µs (±1.16 µs, least 5.00 µs) | 1.20 µs (±422 ns, least 1.00 µs) | 13 ns (±0 ns, least 12 ns) | 0 ns (±0 ns, least 0 ns) | 1.2 KB | 2.2 MB | the engine's own heap |
| Node `--jitless` | Purpose | 32.59 µs (±6.92 µs, least 20.29 µs) | 78.88 µs (±130.14 µs, least 36.25 µs) | ? | 57 ns (±1 ns, least 55 ns) | 30 ns (±1 ns, least 29 ns) | 0 B | 45.9 MB | the engine's own heap |
| Node (JIT) | Purpose | 29.05 µs (±8.28 µs, least 18.83 µs) | 38.77 µs (±2.60 µs, least 36.33 µs) | ? | 9 ns (±0 ns, least 8 ns) | 2 ns (±0 ns, least 2 ns) | 0 B | 53.2 MB | the engine's own heap |
| Wax | Normal | 4.46 µs (±27 ns, least 4.41 µs) | 153 ns (±8 ns, least 136 ns) | 529 ns (±11 ns, least 516 ns) | 20 ns (±0 ns, least 20 ns) | 41 ns (±1 ns, least 40 ns) | 512 B | 10.3 MB | counted by Wax |
| Luau (interpreter) | Normal | 4.85 µs (±172 ns, least 4.63 µs) | 180 ns (±6 ns, least 172 ns) | ? | 35 ns (±2 ns, least 33 ns) | 18 ns (±0 ns, least 17 ns) | 2.0 KB | 6.3 MB | the engine's own heap |
| LuaJIT `-joff` | Normal | 1.77 µs (±23 ns, least 1.74 µs) | 179 ns (±7 ns, least 173 ns) | 279 ns (±7 ns, least 271 ns) | 27 ns (±1 ns, least 26 ns) | 14 ns (±1 ns, least 13 ns) | 1.0 KB | 5.2 MB | the engine's own heap |
| LuaJIT (JIT) | Normal | 1.79 µs (±21 ns, least 1.76 µs) | 377 ns (±53 ns, least 331 ns) | 415 ns (±131 ns, least 245 ns) | 96 ns (±4 ns, least 93 ns) | 112 ns (±16 ns, least 99 ns) | 1.0 KB | 6.1 MB | the engine's own heap |
| Node `--jitless` | Normal | 1.13 µs (±22 ns, least 1.09 µs) | 655 ns (±12 ns, least 634 ns) | ? | 49 ns (±1 ns, least 48 ns) | 24 ns (±1 ns, least 23 ns) | 643 B | 48.8 MB | the engine's own heap |
| Node (JIT) | Normal | 1.10 µs (±26 ns, least 1.06 µs) | 658 ns (±11 ns, least 640 ns) | ? | 21 ns (±0 ns, least 21 ns) | 6 ns (±1 ns, least 5 ns) | 643 B | 56.1 MB | the engine's own heap |
| Wax | Ceil.source | 4.44 µs (±41 ns, least 4.37 µs) | 153 ns (±7 ns, least 144 ns) | 527 ns (±13 ns, least 514 ns) | 20 ns (±0 ns, least 20 ns) | 41 ns (±0 ns, least 40 ns) | 512 B | 10.2 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.machine | 4.44 µs (±45 ns, least 4.37 µs) | 157 ns (±9 ns, least 140 ns) | 521 ns (±10 ns, least 510 ns) | 20 ns (±0 ns, least 20 ns) | 41 ns (±0 ns, least 41 ns) | 512 B | 10.3 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.program | 3.84 µs (±39 ns, least 3.79 µs) | 142 ns (±7 ns, least 133 ns) | 454 ns (±19 ns, least 439 ns) | 16 ns (±0 ns, least 16 ns) | 36 ns (±1 ns, least 36 ns) | 512 B | 10.1 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.machine.program | 3.82 µs (±33 ns, least 3.79 µs) | 142 ns (±6 ns, least 132 ns) | 446 ns (±16 ns, least 432 ns) | 17 ns (±0 ns, least 17 ns) | 36 ns (±0 ns, least 36 ns) | 512 B | 10.1 MB | counted by Wax; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 4.87 µs (±213 ns, least 4.69 µs) | 179 ns (±6 ns, least 168 ns) | ? | 34 ns (±1 ns, least 32 ns) | 19 ns (±4 ns, least 17 ns) | 2.0 KB | 6.3 MB | the engine's own heap; the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 1.78 µs (±25 ns, least 1.74 µs) | 177 ns (±5 ns, least 167 ns) | 285 ns (±12 ns, least 270 ns) | 28 ns (±1 ns, least 27 ns) | 15 ns (±3 ns, least 13 ns) | 1.0 KB | 5.2 MB | the engine's own heap; the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.80 µs (±21 ns, least 1.77 µs) | 345 ns (±7 ns, least 333 ns) | 463 ns (±97 ns, least 242 ns) | 95 ns (±2 ns, least 93 ns) | 106 ns (±10 ns, least 100 ns) | 1.0 KB | 6.1 MB | the engine's own heap; the Normal program stands in |
| Node `--jitless` | Ceil.source | 1.14 µs (±21 ns, least 1.12 µs) | 661 ns (±16 ns, least 639 ns) | ? | 50 ns (±1 ns, least 49 ns) | 23 ns (±1 ns, least 23 ns) | 643 B | 48.8 MB | the engine's own heap; the Normal program stands in |
| Node (JIT) | Ceil.source | 1.09 µs (±19 ns, least 1.06 µs) | 664 ns (±15 ns, least 639 ns) | ? | 21 ns (±0 ns, least 21 ns) | 6 ns (±1 ns, least 5 ns) | 643 B | 56.0 MB | the engine's own heap; the Normal program stands in |

## What Wax's checks cost (Purpose)

D58 asks for the cost of Wax's checks to be measured, not guessed. Each row runs a Normal program on a build of the VM with one kind of check left out. Those builds exist only for this table: a script never runs without its checks (D17).

| Benchmark | With every check | Without the-float-check |
|---|---|---|
| `fib(32)`, recursive | 30.01 ms | 31.41 ms (+4.6%) |
| n-body, 100,000 steps | 66.31 ms | 59.64 ms (-10.1%) |
| spectral-norm, size 200 | 18.19 ms | 18.15 ms (-0.2%) |
| fannkuch-redux, 9 | 103.03 ms | 106.54 ms (+3.4%) |
| word count, 500,000 words | 26.27 ms | 26.52 ms (+1.0%) |
| text building, 20,000 joins | 337.39 µs | 336.71 µs (-0.2%) |
| binary-trees, depth 14 | 100.67 ms | 99.93 ms (-0.7%) |

## The big number types against Python (D155, D159), Normal

Python's built-ins are the bar: `int` for `HugeWhole`, and `decimal` for `Decimal` (set to decimal128's rules) and `HugeDecimal` (with room for every digit, so it's exact). `gmpy2`, Python's binding to GMP, is shown for reference, with no target; it has no decimal type, so it runs the `HugeWhole` programs only. The `Float` row shows what exactness costs.

| Program | Wax mean | Wax deviation | Wax least | Wax peak memory | Python mean | Python least | `gmpy2` mean |
|---|---|---|---|---|---|---|---|
| `HugeWhole`: 3000 factorial, 9,131 digits | 1.36 ms | 17.04 µs | 1.32 ms | 3.9 MB | 1.56 ms | 1.54 ms | 299.99 µs |
| `HugeWhole`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.39 ms | 16.85 µs | 1.37 ms | 3.6 MB | 1.53 ms | 1.51 ms | 1.11 ms |
| `Decimal`: 1,000,000 prices summed with tax, then split three ways | 113.47 ms | 332.41 µs | 112.89 ms | 3.1 MB | 163.29 ms | 163.08 ms | – |
| `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 70.14 ms | 94.86 µs | 69.99 ms | 3.1 MB | 82.04 ms | 81.24 ms | – |
| `HugeDecimal`: 2,000 years of exact 5% interest, 4,048 digits | 438.11 µs | 10.86 µs | 414.92 µs | 3.6 MB | 903.98 µs | 884.96 µs | – |
| `HugeDecimal`: the money sums, kept exactly | 93.30 ms | 1.67 ms | 89.86 ms | 3.1 MB | 160.19 ms | 159.89 ms | – |
| the money sums in `Float`s, as a yardstick | 10.63 ms | 161.04 µs | 10.31 ms | 2.9 MB | – | – | – |

## Door calls through C (D136, D152), Purpose

A loop calling a host door 1,000,000 times, each call handing it two whole numbers it multiplies and adds to a total; the time is the best of seven runs, divided by the calls. Wax's door is written in C, through Wax's C API (`crates/wax-c/tests/api_test.c`), and in Rust, which the C API aims to match. `LuaJIT`'s is a C function registered with its C API, reading its numbers with `luaL_checkinteger`, as Wax's door checks their kinds (`bench/drivers/doors.luajit.c`). Luau's C library isn't installed here, so it has no row.

| Engine | Door written in | Each call | Notes |
|---|---|---|---|
| Wax | C | 15 ns | |
| Wax | Rust | 8 ns | |
| LuaJIT `-joff` | C | 7 ns | |
| LuaJIT (JIT) | C | 7 ns | |
