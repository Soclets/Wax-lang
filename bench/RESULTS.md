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
- **How busy the machine was** (load averages over 1, 5 and 15 minutes): `{ 2.15 1.95 1.94 }` before, `{ 1.86 1.97 1.94 }` after. Other sessions were working on this machine during the run.
- **Runs:** each row is one process; `run` is called once (the first run), twice more to warm up, then 10 times, timed. The warmed-up Node and Java rows warm up 30 times instead; the from-cold Node row not at all.
- **Peak memory** is the whole process's, as the system reports it. **Load** is how long loading the script takes: inside the process for Wax (cold, then warm, when Wax reuses what it compiled for the same text), and as a whole process that starts, loads and stops for every engine.
- **Kinds:** Purpose isolates one thing; Normal is written plainly; Ceil is tuned. `Ceil.source` runs the tuned program on the usual build. `Ceil.machine` builds Wax's VM for this exact CPU, `Ceil.program` builds it with a profile of the benchmarks' own run, and `Ceil.machine.program` does both; a script is never compiled for a CPU (D46), so those apply to the VM. Luau, LuaJIT, Node and Java are the installed builds in every kind.

## D57's goals, judged Normal against Normal (D58)

| Goal | Benchmark | Wax | Against | Verdict |
|---|---|---|---|---|
| 1. Faster than Luau's interpreter | `fib(32)`, recursive | 32.04 ms | 72.79 ms | **met**: Wax takes 44% of its time |
| 1. Faster than Luau's interpreter | n-body, 100,000 steps | 53.97 ms | 70.47 ms | **met**: Wax takes 77% of its time |
| 1. Faster than Luau's interpreter | spectral-norm, size 200 | 18.53 ms | 28.03 ms | **met**: Wax takes 66% of its time |
| 1. Faster than Luau's interpreter | fannkuch-redux, 9 | 104.84 ms | 232.58 ms | **met**: Wax takes 45% of its time |
| 1. Faster than Luau's interpreter | word count, 500,000 words | 25.07 ms | 30.66 ms | **met**: Wax takes 82% of its time |
| 1. Faster than Luau's interpreter | text building, 20,000 joins | 359.46 µs | 162.12 ms | **met**: Wax takes 0.2% of its time |
| 1. Faster than Luau's interpreter | binary-trees, depth 14 | 98.91 ms | 131.27 ms | **met**: Wax takes 75% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.16 ms | 3.62 ms | **met**: Wax takes 60% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, resuming each | 20 ns | 34 ns | **met**: Wax takes 58% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from the same text | 158 ns | 183 ns | **met**: Wax takes 86% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from a text of its own | 4.51 µs | 4.87 µs | **met**: Wax takes 93% of its time |
| 1. Faster than LuaJIT's interpreter | `fib(32)`, recursive | 32.04 ms | 34.03 ms | **met**: Wax takes 94% of its time |
| 1. Faster than LuaJIT's interpreter | n-body, 100,000 steps | 53.97 ms | 72.86 ms | **met**: Wax takes 74% of its time |
| 1. Faster than LuaJIT's interpreter | spectral-norm, size 200 | 18.53 ms | 47.81 ms | **met**: Wax takes 39% of its time |
| 1. Faster than LuaJIT's interpreter | fannkuch-redux, 9 | 104.84 ms | 147.21 ms | **met**: Wax takes 71% of its time |
| 1. Faster than LuaJIT's interpreter | word count, 500,000 words | 25.07 ms | 32.87 ms | **met**: Wax takes 76% of its time |
| 1. Faster than LuaJIT's interpreter | text building, 20,000 joins | 359.46 µs | 42.07 ms | **met**: Wax takes 0.9% of its time |
| 1. Faster than LuaJIT's interpreter | binary-trees, depth 14 | 98.91 ms | 129.82 ms | **met**: Wax takes 76% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.16 ms | 2.93 ms | **met**: Wax takes 74% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, resuming each | 20 ns | 28 ns | **met**: Wax takes 73% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from the same text | 158 ns | 180 ns | **met**: Wax takes 87% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from a text of its own | 4.51 µs | 1.79 µs | for reference, no target (D150) |
| D171, D176. Within twice LuaJIT loading its own bytecode | patrolling scripts, loading each from a compiled file of its own | 545 ns | 280 ns | **met**: Wax takes 194% of its time |
| D176. Loading the same compiled file again | patrolling scripts, each loaded from one `.waxc` file, reusing what was verified | 140 ns | | for reference, no target |
| D171. Checking a `.waxc` file's signature, once per file | patrolling scripts, loading each signed file of its own, signature checked | 40.29 µs | | for reference, no target |
| D152. A door call through C as fast as a Rust door | 1,000,000 door calls from a loop | 13 ns | a Rust door: 8 ns; LuaJIT's C API: 7 ns | an aim, no target: 1.6× a Rust door's time |
| D155. Faster than Python's built-ins | `HugeWhole`: 3000 factorial, 9,131 digits | 1.37 ms | 1.60 ms | **met**: Wax takes 85% of its time |
| D155. Faster than Python's built-ins | `HugeWhole`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.39 ms | 1.55 ms | **met**: Wax takes 90% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 prices summed with tax, then split three ways | 114.83 ms | 162.71 ms | **met**: Wax takes 71% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 73.83 ms | 85.06 ms | **met**: Wax takes 87% of its time |
| D155. Faster than Python's built-ins | `HugeDecimal`: 2,000 years of exact 5% interest, 4,048 digits | 445.39 µs | 901.72 µs | **met**: Wax takes 49% of its time |
| D155. Faster than Python's built-ins | `HugeDecimal`: the money sums, kept exactly | 95.37 ms | 167.55 ms | **met**: Wax takes 57% of its time |
| 2. Faster than V8 `--jitless` | `fib(32)`, recursive | 32.04 ms | 95.18 ms | **met**: Wax takes 34% of its time |
| 2. Faster than V8 `--jitless` | n-body, 100,000 steps | 53.97 ms | 182.53 ms | **met**: Wax takes 30% of its time |
| 2. Within twice V8 `--jitless` | word count, 500,000 words | 25.07 ms | 51.56 ms | **met**: Wax takes 49% of its time |
| 2. Within twice V8 `--jitless` | text building, 20,000 joins | 359.46 µs | 523.05 µs | **met**: Wax takes 69% of its time |
| 6. Pausing costs about as much as a call | patrolling scripts | resume 20 ns | host call 38 ns | **met** |
| 5. Thousands of scripts, each costing kilobytes | patrolling scripts | 512 B each, counted | | **met** |

Goal 3, full V8 with its JITs, has no target, nor has LuaJIT with its JIT (D142): their rows are in every table for reference. Loading a script from a text of its own is judged against Luau's interpreter alone, with LuaJIT's shown beside it (D150). Goal 7 holds for every number here: every check was on, except in the table that measures what the checks cost.

## Java's interpreter, for reference, Normal against Normal

HotSpot's bytecode interpreter alone (`java -Xint`), each program compiled by `javac` before it runs, with Luau's interpreter beside it. No goal is set against Java; these are measured only.

| Benchmark | Wax | Java `-Xint` | Luau (interpreter) | Wax's share of Java's time |
|---|---|---|---|---|
| `fib(32)`, recursive | 32.04 ms | 90.71 ms | 72.79 ms | 35% |
| n-body, 100,000 steps | 53.97 ms | 68.57 ms | 70.47 ms | 79% |
| spectral-norm, size 200 | 18.53 ms | 27.96 ms | 28.03 ms | 66% |
| fannkuch-redux, 9 | 104.84 ms | 127.12 ms | 232.58 ms | 82% |
| word count, 500,000 words | 25.07 ms | 808.97 ms | 30.66 ms | 3.1% |
| text building, 20,000 joins | 359.46 µs | 115.49 ms | 162.12 ms | 0.3% |
| binary-trees, depth 14 | 98.91 ms | 158.90 ms | 131.27 ms | 62% |

## `fib(32)`, recursive

Tests: calls. Purpose isolates calls alone: a procedure calling itself 1,000 deep, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 87.88 ms | 888.20 µs | 86.85 ms | 105.51 ms | 3.0 MB | 377 B | 857.67 µs cold, 500 ns warm; 2.47 ms as a whole process | 32.0 KB counted by Wax; 176 B compiled |
| Luau (interpreter) | Purpose | 197.87 ms | 510.86 µs | 197.38 ms | 197.42 ms | 4.9 MB | 339 B | 5.48 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 90.11 ms | 864.66 µs | 88.67 ms | 89.29 ms | 1.9 MB | 339 B | 2.55 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 44.68 ms | 228.69 µs | 44.30 ms | 46.39 ms | 2.3 MB | 339 B | 2.59 ms as a whole process |  |
| Node `--jitless` | Purpose | 321.79 ms | 1.29 ms | 320.33 ms | 323.81 ms | 43.6 MB | 362 B | 18.81 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 121.24 ms | 587.68 µs | 120.66 ms | 122.02 ms | 49.4 MB | 362 B | 18.88 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 125.83 ms | 6.35 ms | 120.68 ms | 124.97 ms | 49.2 MB | 362 B | 19.47 ms as a whole process |  |
| Java `-Xint` | Purpose | 208.31 ms | 1.97 ms | 205.18 ms | 208.83 ms | 38.6 MB | 373 B | 16.96 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 42.90 ms | 319.27 µs | 42.66 ms | 44.46 ms | 41.9 MB | 373 B | 17.30 ms as a whole process |  |
| Wax | Normal | 32.04 ms | 240.25 µs | 31.53 ms | 31.34 ms | 2.9 MB | 169 B | 85.75 µs cold, 209 ns warm; 2.64 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled |
| Luau (interpreter) | Normal | 72.79 ms | 839.34 µs | 71.20 ms | 71.74 ms | 4.8 MB | 143 B | 5.19 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 34.03 ms | 169.47 µs | 33.84 ms | 33.66 ms | 1.9 MB | 143 B | 2.55 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 7.11 ms | 18.81 µs | 7.09 ms | 7.39 ms | 2.2 MB | 143 B | 2.51 ms as a whole process |  |
| Node `--jitless` | Normal | 95.18 ms | 727.86 µs | 93.93 ms | 94.83 ms | 43.5 MB | 137 B | 19.37 ms as a whole process |  |
| Node (JIT), from cold | Normal | 9.84 ms | 231.26 µs | 9.61 ms | 10.82 ms | 48.6 MB | 137 B | 19.59 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 9.50 ms | 154.10 µs | 9.40 ms | 10.60 ms | 48.7 MB | 137 B | 18.56 ms as a whole process |  |
| Java `-Xint` | Normal | 90.71 ms | 1.05 ms | 88.06 ms | 87.86 ms | 38.5 MB | 153 B | 17.10 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 2.91 ms | 101.06 µs | 2.81 ms | 3.16 ms | 42.0 MB | 153 B | 17.60 ms as a whole process |  |
| Wax | Ceil.source | 31.39 ms | 412.88 µs | 30.90 ms | 31.87 ms | 2.9 MB | 169 B | 84.58 µs cold, 209 ns warm; 2.67 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 30.66 ms | 325.62 µs | 29.99 ms | 50.87 ms | 2.9 MB | 169 B | 1.15 ms cold, 792 ns warm; 2.72 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.program | 28.17 ms | 276.91 µs | 27.72 ms | 49.43 ms | 2.6 MB | 169 B | 845.38 µs cold, 584 ns warm; 2.73 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 30.17 ms | 347.87 µs | 29.64 ms | 48.83 ms | 2.6 MB | 169 B | 786.29 µs cold, 667 ns warm; 2.64 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 70.46 ms | 404.17 µs | 69.74 ms | 71.70 ms | 4.8 MB | 143 B | 5.16 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 33.85 ms | 51.07 µs | 33.79 ms | 33.62 ms | 1.9 MB | 143 B | 2.50 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 7.13 ms | 13.66 µs | 7.11 ms | 7.95 ms | 2.2 MB | 143 B | 2.39 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 93.26 ms | 1.34 ms | 91.42 ms | 95.70 ms | 43.5 MB | 137 B | 19.07 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 9.50 ms | 234.61 µs | 9.39 ms | 10.49 ms | 48.6 MB | 137 B | 19.60 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 9.57 ms | 111.27 µs | 9.48 ms | 10.26 ms | 48.6 MB | 137 B | 19.49 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 88.29 ms | 768.67 µs | 87.24 ms | 89.83 ms | 38.5 MB | 153 B | 16.75 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 2.97 ms | 100.11 µs | 2.90 ms | 3.25 ms | 41.9 MB | 153 B | 17.76 ms as a whole process | the Normal program stands in |

## n-body, 100,000 steps

Tests: float maths, records. Purpose isolates float maths on one record's fields, 5,000,000 times, with nothing called or allocated.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 49.67 ms | 3.05 ms | 46.51 ms | 49.50 ms | 2.9 MB | 532 B | 166.58 µs cold, 292 ns warm; 2.84 ms as a whole process | 512 B counted by Wax; 232 B compiled |
| Luau (interpreter) | Purpose | 92.72 ms | 424.38 µs | 91.82 ms | 92.60 ms | 4.8 MB | 433 B | 5.30 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 77.55 ms | 546.76 µs | 76.77 ms | 76.50 ms | 1.9 MB | 433 B | 2.49 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 6.71 ms | 62.67 µs | 6.57 ms | 6.70 ms | 2.1 MB | 433 B | 2.37 ms as a whole process |  |
| Node `--jitless` | Purpose | 253.25 ms | 15.30 ms | 244.96 ms | 244.09 ms | 46.5 MB | 460 B | 19.57 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 18.42 ms | 186.92 µs | 18.23 ms | 18.77 ms | 50.5 MB | 460 B | 18.96 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 18.46 ms | 150.88 µs | 18.29 ms | 19.20 ms | 50.4 MB | 460 B | 20.24 ms as a whole process |  |
| Java `-Xint` | Purpose | 99.65 ms | 1.69 ms | 96.95 ms | 97.09 ms | 38.5 MB | 522 B | 18.62 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 6.31 ms | 186.63 µs | 6.11 ms | 16.45 ms | 42.0 MB | 522 B | 17.96 ms as a whole process |  |
| Wax | Normal | 53.97 ms | 442.57 µs | 53.32 ms | 53.69 ms | 3.6 MB | 3.4 KB | 304.58 µs cold, 250 ns warm; 2.79 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Luau (interpreter) | Normal | 70.47 ms | 503.65 µs | 69.74 ms | 70.21 ms | 4.8 MB | 3.0 KB | 5.86 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 72.86 ms | 642.13 µs | 71.69 ms | 73.83 ms | 1.9 MB | 3.0 KB | 2.55 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 5.24 ms | 36.57 µs | 5.17 ms | 5.42 ms | 2.2 MB | 3.0 KB | 2.50 ms as a whole process |  |
| Node `--jitless` | Normal | 182.53 ms | 3.72 ms | 178.04 ms | 188.84 ms | 48.4 MB | 3.1 KB | 20.12 ms as a whole process |  |
| Node (JIT), from cold | Normal | 3.94 ms | 46.72 µs | 3.88 ms | 5.79 ms | 52.2 MB | 3.1 KB | 20.47 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 3.94 ms | 27.92 µs | 3.89 ms | 5.92 ms | 52.2 MB | 3.1 KB | 20.54 ms as a whole process |  |
| Java `-Xint` | Normal | 68.57 ms | 1.12 ms | 67.37 ms | 69.49 ms | 38.5 MB | 3.4 KB | 17.59 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 3.54 ms | 68.14 µs | 3.46 ms | 7.81 ms | 43.7 MB | 3.4 KB | 18.14 ms as a whole process |  |
| Wax | Ceil.source | 50.20 ms | 451.68 µs | 49.26 ms | 51.00 ms | 3.4 MB | 3.4 KB | 280.38 µs cold, 292 ns warm; 2.90 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.machine | 48.72 ms | 545.30 µs | 47.75 ms | 47.78 ms | 3.4 MB | 3.4 KB | 288.42 µs cold, 417 ns warm; 2.85 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.program | 42.42 ms | 156.58 µs | 42.24 ms | 43.27 ms | 3.1 MB | 3.4 KB | 280.21 µs cold, 250 ns warm; 2.75 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.machine.program | 40.97 ms | 167.57 µs | 40.73 ms | 40.89 ms | 3.2 MB | 3.4 KB | 273.71 µs cold, 208 ns warm; 2.99 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Luau (interpreter) | Ceil.source | 70.29 ms | 272.98 µs | 69.88 ms | 70.51 ms | 4.9 MB | 3.0 KB | 5.28 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 72.40 ms | 285.93 µs | 71.90 ms | 71.58 ms | 1.9 MB | 3.0 KB | 2.60 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 5.27 ms | 53.99 µs | 5.22 ms | 5.51 ms | 2.2 MB | 3.0 KB | 2.60 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 182.11 ms | 4.16 ms | 176.07 ms | 183.00 ms | 48.3 MB | 3.1 KB | 19.69 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 3.97 ms | 88.97 µs | 3.86 ms | 5.72 ms | 52.2 MB | 3.1 KB | 19.65 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 3.90 ms | 26.06 µs | 3.86 ms | 5.72 ms | 52.2 MB | 3.1 KB | 19.22 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 63.57 ms | 2.32 ms | 61.32 ms | 62.40 ms | 38.5 MB | 3.4 KB | 17.31 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 3.51 ms | 51.73 µs | 3.43 ms | 5.63 ms | 43.7 MB | 3.4 KB | 18.38 ms as a whole process | the Normal program stands in |

## spectral-norm, size 200

Tests: loops, arrays, floats. Purpose isolates a loop over a list of 1,000 floats, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 13.87 ms | 103.04 µs | 13.77 ms | 13.94 ms | 3.1 MB | 393 B | 129.17 µs cold, 250 ns warm; 2.68 ms as a whole process | 8.5 KB counted by Wax; 216 B compiled |
| Luau (interpreter) | Purpose | 46.07 ms | 427.91 µs | 45.50 ms | 45.43 ms | 4.8 MB | 366 B | 5.26 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 77.49 ms | 117.70 µs | 77.33 ms | 78.11 ms | 2.0 MB | 366 B | 2.44 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 22.56 ms | 315.64 µs | 22.15 ms | 22.89 ms | 2.2 MB | 366 B | 2.52 ms as a whole process |  |
| Node `--jitless` | Purpose | 380.08 ms | 6.56 ms | 371.77 ms | 392.06 ms | 48.8 MB | 398 B | 19.50 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 35.35 ms | 37.06 ms | 16.02 ms | 20.54 ms | 52.8 MB | 398 B | 19.94 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 14.66 ms | 206.74 µs | 14.36 ms | 19.51 ms | 55.3 MB | 398 B | 19.29 ms as a whole process |  |
| Java `-Xint` | Purpose | 79.08 ms | 3.25 ms | 75.65 ms | 79.26 ms | 38.6 MB | 426 B | 17.43 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 10.20 ms | 174.31 µs | 9.96 ms | 17.80 ms | 42.6 MB | 426 B | 18.14 ms as a whole process |  |
| Wax | Normal | 18.53 ms | 208.99 µs | 18.27 ms | 18.36 ms | 3.2 MB | 1.2 KB | 178.54 µs cold, 208 ns warm; 2.82 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled |
| Luau (interpreter) | Normal | 28.03 ms | 522.02 µs | 27.38 ms | 28.47 ms | 4.9 MB | 981 B | 5.44 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 47.81 ms | 814.57 µs | 46.57 ms | 49.74 ms | 2.0 MB | 981 B | 2.55 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 1.57 ms | 30.36 µs | 1.53 ms | 1.77 ms | 2.3 MB | 981 B | 2.47 ms as a whole process |  |
| Node `--jitless` | Normal | 66.82 ms | 372.66 µs | 66.38 ms | 67.74 ms | 48.5 MB | 1.0 KB | 19.41 ms as a whole process |  |
| Node (JIT), from cold | Normal | 1.62 ms | 171.09 µs | 1.48 ms | 3.53 ms | 52.8 MB | 1.0 KB | 18.93 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 1.65 ms | 27.61 µs | 1.61 ms | 3.28 ms | 52.8 MB | 1.0 KB | 18.99 ms as a whole process |  |
| Java `-Xint` | Normal | 27.96 ms | 1.52 ms | 26.72 ms | 27.04 ms | 39.2 MB | 1.1 KB | 17.46 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 696.76 µs | 63.47 µs | 668.25 µs | 4.52 ms | 44.8 MB | 1.1 KB | 17.98 ms as a whole process |  |
| Wax | Ceil.source | 18.58 ms | 215.83 µs | 18.32 ms | 18.18 ms | 3.2 MB | 1.2 KB | 159.33 µs cold, 292 ns warm; 2.75 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 17.60 ms | 169.68 µs | 17.39 ms | 17.86 ms | 3.2 MB | 1.2 KB | 156.75 µs cold, 333 ns warm; 2.83 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.program | 19.60 ms | 185.16 µs | 19.40 ms | 19.77 ms | 2.9 MB | 1.2 KB | 153.58 µs cold, 208 ns warm; 2.69 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 17.99 ms | 110.68 µs | 17.88 ms | 18.24 ms | 2.9 MB | 1.2 KB | 142.67 µs cold, 167 ns warm; 2.65 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 27.87 ms | 518.59 µs | 27.35 ms | 27.66 ms | 4.8 MB | 981 B | 5.33 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 44.39 ms | 609.79 µs | 43.45 ms | 48.27 ms | 2.0 MB | 981 B | 2.56 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.61 ms | 50.70 µs | 1.55 ms | 1.72 ms | 2.3 MB | 981 B | 2.71 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 63.50 ms | 556.13 µs | 62.62 ms | 65.37 ms | 48.6 MB | 1.0 KB | 20.06 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 1.65 ms | 160.40 µs | 1.53 ms | 3.31 ms | 53.1 MB | 1.0 KB | 21.09 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 1.73 ms | 35.52 µs | 1.69 ms | 4.15 ms | 53.0 MB | 1.0 KB | 20.17 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 27.11 ms | 390.30 µs | 26.64 ms | 26.82 ms | 39.3 MB | 1.1 KB | 17.03 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 680.40 µs | 48.55 µs | 654.88 µs | 4.46 ms | 44.7 MB | 1.1 KB | 17.51 ms as a whole process | the Normal program stands in |

## fannkuch-redux, 9

Tests: array shuffling, `Whole` maths. Purpose isolates reversing a list of 16 whole numbers in place, 1,000,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 82.99 ms | 1.55 ms | 80.39 ms | 80.10 ms | 3.0 MB | 596 B | 118.79 µs cold, 208 ns warm; 2.74 ms as a whole process | 688 B counted by Wax; 280 B compiled |
| Luau (interpreter) | Purpose | 88.37 ms | 749.89 µs | 87.49 ms | 89.08 ms | 4.8 MB | 523 B | 5.12 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 53.28 ms | 562.39 µs | 52.45 ms | 51.84 ms | 1.9 MB | 523 B | 2.52 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 6.20 ms | 9.08 µs | 6.18 ms | 6.26 ms | 2.2 MB | 523 B | 2.45 ms as a whole process |  |
| Node `--jitless` | Purpose | 146.63 ms | 761.14 µs | 144.94 ms | 148.49 ms | 43.5 MB | 568 B | 19.59 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 3.68 ms | 26.57 µs | 3.65 ms | 4.55 ms | 49.4 MB | 568 B | 19.22 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 3.68 ms | 31.96 µs | 3.64 ms | 4.50 ms | 49.5 MB | 568 B | 19.22 ms as a whole process |  |
| Java `-Xint` | Purpose | 86.18 ms | 1.22 ms | 84.87 ms | 89.57 ms | 38.4 MB | 578 B | 16.82 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 3.54 ms | 68.69 µs | 3.47 ms | 5.94 ms | 42.1 MB | 578 B | 18.82 ms as a whole process |  |
| Wax | Normal | 104.84 ms | 4.52 ms | 102.30 ms | 103.33 ms | 3.3 MB | 1.8 KB | 161.08 µs cold, 250 ns warm; 2.91 ms as a whole process | 984 B counted by Wax; 664 B compiled |
| Luau (interpreter) | Normal | 232.58 ms | 23.97 ms | 215.07 ms | 227.65 ms | 4.8 MB | 1.7 KB | 5.59 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 147.21 ms | 2.32 ms | 145.66 ms | 147.49 ms | 2.0 MB | 1.7 KB | 2.56 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 49.37 ms | 1.18 ms | 47.94 ms | 47.91 ms | 2.3 MB | 1.7 KB | 2.63 ms as a whole process |  |
| Node `--jitless` | Normal | 159.01 ms | 1.74 ms | 155.34 ms | 163.71 ms | 45.6 MB | 1.7 KB | 20.42 ms as a whole process |  |
| Node (JIT), from cold | Normal | 14.54 ms | 75.83 µs | 14.39 ms | 16.16 ms | 52.2 MB | 1.7 KB | 19.99 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 14.74 ms | 126.79 µs | 14.53 ms | 16.16 ms | 52.2 MB | 1.7 KB | 20.40 ms as a whole process |  |
| Java `-Xint` | Normal | 127.12 ms | 1.32 ms | 125.05 ms | 128.22 ms | 51.2 MB | 1.7 KB | 18.58 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 12.86 ms | 296.89 µs | 12.39 ms | 19.06 ms | 84.4 MB | 1.7 KB | 18.85 ms as a whole process |  |
| Wax | Ceil.source | 109.79 ms | 10.93 ms | 102.11 ms | 103.97 ms | 3.3 MB | 1.8 KB | 163.38 µs cold, 250 ns warm; 3.05 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 101.83 ms | 1.33 ms | 99.88 ms | 102.83 ms | 3.2 MB | 1.8 KB | 156.58 µs cold, 291 ns warm; 2.84 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.program | 97.37 ms | 748.38 µs | 96.79 ms | 96.92 ms | 2.9 MB | 1.8 KB | 130.21 µs cold, 250 ns warm; 2.85 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 98.98 ms | 430.78 µs | 98.55 ms | 99.53 ms | 3.0 MB | 1.8 KB | 147.33 µs cold, 208 ns warm; 2.74 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 225.48 ms | 14.66 ms | 208.32 ms | 215.45 ms | 4.8 MB | 1.7 KB | 5.85 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 148.41 ms | 2.10 ms | 146.13 ms | 146.05 ms | 2.0 MB | 1.7 KB | 2.47 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 49.03 ms | 639.91 µs | 48.02 ms | 48.86 ms | 2.3 MB | 1.7 KB | 2.46 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 165.43 ms | 8.05 ms | 156.60 ms | 157.66 ms | 45.5 MB | 1.7 KB | 22.03 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 14.99 ms | 201.08 µs | 14.78 ms | 17.21 ms | 52.1 MB | 1.7 KB | 20.58 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 14.21 ms | 69.33 µs | 14.07 ms | 16.37 ms | 52.2 MB | 1.7 KB | 20.43 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 126.72 ms | 1.62 ms | 125.50 ms | 127.05 ms | 51.2 MB | 1.7 KB | 17.56 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 12.76 ms | 147.89 µs | 12.55 ms | 18.55 ms | 75.3 MB | 1.7 KB | 18.26 ms as a whole process | the Normal program stands in |

## word count, 500,000 words

Tests: `Dict` and `Text`. Purpose isolates looking up and counting 1,000 text keys in a `Dict`, 5,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 60.18 ms | 984.11 µs | 58.76 ms | 60.32 ms | 3.6 MB | 533 B | 120.38 µs cold, 375 ns warm; 2.70 ms as a whole process | 162.0 KB counted by Wax; 328 B compiled |
| Luau (interpreter) | Purpose | 65.96 ms | 3.76 ms | 64.32 ms | 64.79 ms | 4.8 MB | 540 B | 5.17 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 31.67 ms | 5.01 ms | 28.09 ms | 28.58 ms | 2.2 MB | 540 B | 2.49 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 5.58 ms | 30.95 µs | 5.53 ms | 5.16 ms | 2.4 MB | 540 B | 2.46 ms as a whole process |  |
| Node `--jitless` | Purpose | 241.58 ms | 2.45 ms | 238.63 ms | 243.39 ms | 48.8 MB | 514 B | 18.84 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 90.99 ms | 23.69 ms | 66.54 ms | 96.32 ms | 52.7 MB | 514 B | 18.80 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 68.71 ms | 380.49 µs | 68.29 ms | 88.25 ms | 52.7 MB | 514 B | 19.45 ms as a whole process |  |
| Java `-Xint` | Purpose | 1933.02 ms | 7.44 ms | 1923.84 ms | 1948.46 ms | 53.7 MB | 588 B | 17.40 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 36.09 ms | 504.32 µs | 35.49 ms | 63.75 ms | 156.8 MB | 588 B | 18.03 ms as a whole process |  |
| Wax | Normal | 25.07 ms | 189.96 µs | 24.85 ms | 24.91 ms | 4.2 MB | 538 B | 124.08 µs cold, 333 ns warm; 2.51 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled |
| Luau (interpreter) | Normal | 30.66 ms | 297.72 µs | 30.19 ms | 31.05 ms | 6.0 MB | 478 B | 5.23 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 32.87 ms | 801.82 µs | 31.09 ms | 32.23 ms | 3.0 MB | 478 B | 2.60 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 12.65 ms | 570.78 µs | 11.60 ms | 11.74 ms | 3.4 MB | 478 B | 2.59 ms as a whole process |  |
| Node `--jitless` | Normal | 51.56 ms | 539.74 µs | 50.52 ms | 52.87 ms | 56.6 MB | 477 B | 19.04 ms as a whole process |  |
| Node (JIT), from cold | Normal | 35.50 ms | 482.68 µs | 34.91 ms | 35.89 ms | 62.7 MB | 477 B | 19.09 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 35.77 ms | 282.54 µs | 35.33 ms | 35.62 ms | 88.7 MB | 477 B | 18.62 ms as a whole process |  |
| Java `-Xint` | Normal | 808.97 ms | 4.90 ms | 802.41 ms | 812.85 ms | 54.1 MB | 527 B | 16.98 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 14.96 ms | 206.03 µs | 14.72 ms | 32.09 ms | 159.3 MB | 527 B | 17.81 ms as a whole process |  |
| Wax | Ceil.source | 25.01 ms | 131.41 µs | 24.88 ms | 24.99 ms | 4.2 MB | 538 B | 125.67 µs cold, 333 ns warm; 2.69 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 29.97 ms | 6.07 ms | 25.09 ms | 25.24 ms | 4.5 MB | 538 B | 113.71 µs cold, 375 ns warm; 2.84 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.program | 23.21 ms | 198.02 µs | 22.85 ms | 23.28 ms | 4.1 MB | 538 B | 93.38 µs cold, 167 ns warm; 2.88 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 23.16 ms | 163.69 µs | 22.86 ms | 23.30 ms | 4.1 MB | 538 B | 96.92 µs cold, 250 ns warm; 2.83 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 30.37 ms | 229.42 µs | 30.06 ms | 31.17 ms | 6.0 MB | 478 B | 5.42 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 31.91 ms | 432.40 µs | 30.98 ms | 31.26 ms | 3.0 MB | 478 B | 2.46 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 12.77 ms | 466.66 µs | 12.17 ms | 13.05 ms | 3.4 MB | 478 B | 2.49 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 52.96 ms | 675.62 µs | 52.16 ms | 53.47 ms | 56.7 MB | 477 B | 19.86 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 36.66 ms | 311.66 µs | 36.15 ms | 37.34 ms | 62.7 MB | 477 B | 20.41 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 36.11 ms | 616.00 µs | 35.37 ms | 36.80 ms | 88.3 MB | 477 B | 20.86 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 811.62 ms | 4.40 ms | 806.00 ms | 823.71 ms | 54.1 MB | 527 B | 17.26 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 14.84 ms | 220.98 µs | 14.56 ms | 32.59 ms | 159.2 MB | 527 B | 17.81 ms as a whole process | the Normal program stands in |

## text building, 20,000 joins

Tests: joining text many times. Purpose isolates one text growing by two characters, 30,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 298.73 µs | 3.60 µs | 294.54 µs | 336.58 µs | 3.3 MB | 215 B | 78.75 µs cold, 333 ns warm; 2.59 ms as a whole process | 64.6 KB counted by Wax; 96 B compiled |
| Luau (interpreter) | Purpose | 143.53 ms | 804.66 µs | 142.75 ms | 147.19 ms | 10.3 MB | 195 B | 5.22 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 32.35 ms | 87.84 µs | 32.17 ms | 31.40 ms | 3.5 MB | 195 B | 2.50 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 20.94 ms | 159.39 µs | 20.81 ms | 21.27 ms | 3.8 MB | 195 B | 2.43 ms as a whole process |  |
| Node `--jitless` | Purpose | 380.10 µs | 150.59 µs | 244.08 µs | 1.04 ms | 52.6 MB | 223 B | 18.36 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 221.36 µs | 151.85 µs | 93.21 µs | 900.88 µs | 57.8 MB | 223 B | 19.25 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 133.64 µs | 123.84 µs | 55.04 µs | 878.17 µs | 58.0 MB | 223 B | 18.68 ms as a whole process |  |
| Java `-Xint` | Purpose | 103.60 ms | 699.78 µs | 102.46 ms | 124.64 ms | 398.9 MB | 234 B | 18.82 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 26.07 ms | 304.59 µs | 25.73 ms | 57.95 ms | 3 GB | 234 B | 17.66 ms as a whole process |  |
| Wax | Normal | 359.46 µs | 8.52 µs | 349.21 µs | 388.25 µs | 3.5 MB | 182 B | 83.62 µs cold, 375 ns warm; 2.69 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled |
| Luau (interpreter) | Normal | 162.12 ms | 1.22 ms | 160.82 ms | 163.70 ms | 11.7 MB | 138 B | 5.36 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 42.07 ms | 680.35 µs | 41.28 ms | 42.42 ms | 4.9 MB | 138 B | 2.49 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 19.54 ms | 98.56 µs | 19.34 ms | 20.51 ms | 5.3 MB | 138 B | 2.46 ms as a whole process |  |
| Node `--jitless` | Normal | 523.05 µs | 356.64 µs | 288.21 µs | 1.34 ms | 61.5 MB | 155 B | 19.00 ms as a whole process |  |
| Node (JIT), from cold | Normal | 498.88 µs | 467.78 µs | 141.17 µs | 1.41 ms | 65.2 MB | 155 B | 18.88 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 289.22 µs | 326.21 µs | 133.46 µs | 1.05 ms | 69.4 MB | 155 B | 18.96 ms as a whole process |  |
| Java `-Xint` | Normal | 115.49 ms | 1.10 ms | 114.09 ms | 140.16 ms | 399.1 MB | 169 B | 18.48 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 32.69 ms | 371.01 µs | 32.26 ms | 59.99 ms | 1 GB | 169 B | 17.81 ms as a whole process |  |
| Wax | Ceil.source | 347.13 µs | 6.18 µs | 338.79 µs | 375.54 µs | 3.5 MB | 182 B | 83.62 µs cold, 333 ns warm; 2.58 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 352.71 µs | 12.89 µs | 339.75 µs | 376.17 µs | 3.5 MB | 182 B | 82.79 µs cold, 333 ns warm; 2.69 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.program | 290.83 µs | 5.22 µs | 284.83 µs | 318.71 µs | 3.2 MB | 182 B | 78.46 µs cold, 375 ns warm; 2.61 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 292.71 µs | 4.10 µs | 287.42 µs | 346.79 µs | 3.2 MB | 182 B | 65.00 µs cold, 250 ns warm; 2.56 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 162.08 ms | 1.15 ms | 160.19 ms | 164.17 ms | 12.2 MB | 138 B | 5.11 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 41.92 ms | 319.89 µs | 41.47 ms | 41.05 ms | 5.0 MB | 138 B | 2.46 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 19.55 ms | 264.64 µs | 19.27 ms | 20.29 ms | 5.1 MB | 138 B | 2.44 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 503.75 µs | 335.07 µs | 278.96 µs | 1.14 ms | 61.5 MB | 155 B | 19.05 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 499.32 µs | 477.61 µs | 129.00 µs | 1.05 ms | 65.3 MB | 155 B | 18.77 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 279.50 µs | 320.20 µs | 125.71 µs | 1.09 ms | 69.5 MB | 155 B | 19.92 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 11.10 ms | 204.60 µs | 10.83 ms | 10.99 ms | 42.6 MB | 322 B | 17.18 ms as a whole process |  |
| Java (JIT), warmed up | Ceil.source | 112.07 µs | 65.24 µs | 81.62 µs | 1.53 ms | 53.8 MB | 322 B | 17.42 ms as a whole process |  |

## binary-trees, depth 14

Tests: making and dropping heap values (joined by D72). Purpose isolates making and dropping a tree 10 deep, 2,000 times, never reading it.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 72.41 ms | 892.74 µs | 70.52 ms | 75.18 ms | 3.2 MB | 519 B | 106.92 µs cold, 209 ns warm; 2.74 ms as a whole process | 65.9 KB counted by Wax; 216 B compiled |
| Luau (interpreter) | Purpose | 95.58 ms | 1.02 ms | 94.24 ms | 95.26 ms | 4.8 MB | 411 B | 5.23 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 120.74 ms | 959.65 µs | 119.32 ms | 119.96 ms | 2.6 MB | 411 B | 2.41 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 97.19 ms | 8.57 ms | 93.25 ms | 95.69 ms | 2.9 MB | 411 B | 2.81 ms as a whole process |  |
| Node `--jitless` | Purpose | 78.48 ms | 379.06 µs | 77.92 ms | 82.27 ms | 59.8 MB | 444 B | 19.18 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 10.57 ms | 250.60 µs | 10.32 ms | 12.91 ms | 65.8 MB | 444 B | 18.69 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 10.55 ms | 647.33 µs | 10.19 ms | 13.06 ms | 114.9 MB | 444 B | 19.51 ms as a whole process |  |
| Java `-Xint` | Purpose | 145.35 ms | 3.03 ms | 142.25 ms | 154.45 ms | 70.0 MB | 595 B | 17.19 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 10.24 ms | 169.88 µs | 10.03 ms | 15.20 ms | 401.8 MB | 595 B | 17.55 ms as a whole process |  |
| Wax | Normal | 98.91 ms | 1.32 ms | 96.57 ms | 101.48 ms | 8.8 MB | 956 B | 136.62 µs cold, 250 ns warm; 2.56 ms as a whole process | 4.0 MB counted by Wax; 592 B compiled |
| Luau (interpreter) | Normal | 131.27 ms | 6.54 ms | 126.13 ms | 130.33 ms | 43.4 MB | 799 B | 5.51 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 129.82 ms | 1.49 ms | 127.62 ms | 130.59 ms | 41.6 MB | 799 B | 2.48 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 83.41 ms | 1.31 ms | 81.20 ms | 85.01 ms | 43.6 MB | 799 B | 2.49 ms as a whole process |  |
| Node `--jitless` | Normal | 116.61 ms | 2.88 ms | 113.31 ms | 118.94 ms | 213.4 MB | 878 B | 19.55 ms as a whole process |  |
| Node (JIT), from cold | Normal | 14.71 ms | 1.04 ms | 13.57 ms | 19.85 ms | 130.0 MB | 878 B | 19.85 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 13.44 ms | 127.86 µs | 13.18 ms | 17.17 ms | 221.0 MB | 878 B | 19.53 ms as a whole process |  |
| Java `-Xint` | Normal | 158.90 ms | 2.87 ms | 155.27 ms | 164.65 ms | 86.9 MB | 1.0 KB | 18.10 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 9.87 ms | 299.17 µs | 9.61 ms | 17.20 ms | 518.1 MB | 1.0 KB | 17.74 ms as a whole process |  |
| Wax | Ceil.source | 100.59 ms | 1.23 ms | 98.91 ms | 103.40 ms | 8.8 MB | 956 B | 151.00 µs cold, 208 ns warm; 2.80 ms as a whole process | 4.0 MB counted by Wax; 592 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 101.40 ms | 1.22 ms | 98.51 ms | 101.07 ms | 8.8 MB | 956 B | 136.04 µs cold, 334 ns warm; 2.80 ms as a whole process | 4.0 MB counted by Wax; 592 B compiled; the Normal program stands in |
| Wax | Ceil.program | 86.45 ms | 610.93 µs | 85.47 ms | 87.79 ms | 8.5 MB | 956 B | 107.79 µs cold, 125 ns warm; 2.80 ms as a whole process | 4.0 MB counted by Wax; 592 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 94.22 ms | 477.40 µs | 93.71 ms | 93.80 ms | 8.5 MB | 956 B | 111.50 µs cold, 167 ns warm; 2.77 ms as a whole process | 4.0 MB counted by Wax; 592 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 140.12 ms | 17.03 ms | 130.57 ms | 133.14 ms | 40.3 MB | 799 B | 5.30 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 131.40 ms | 1.67 ms | 128.33 ms | 131.37 ms | 41.6 MB | 799 B | 3.21 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 84.50 ms | 1.28 ms | 81.88 ms | 91.66 ms | 40.5 MB | 799 B | 2.56 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 116.23 ms | 2.57 ms | 114.37 ms | 118.16 ms | 213.6 MB | 878 B | 19.95 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 14.50 ms | 884.09 µs | 13.66 ms | 17.24 ms | 129.5 MB | 878 B | 19.94 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 13.55 ms | 150.84 µs | 13.39 ms | 17.79 ms | 224.1 MB | 878 B | 18.90 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 158.48 ms | 1.17 ms | 156.98 ms | 165.08 ms | 87.0 MB | 1.0 KB | 17.13 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 9.78 ms | 288.53 µs | 9.55 ms | 17.15 ms | 518.2 MB | 1.0 KB | 17.71 ms as a whole process | the Normal program stands in |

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
| Wax | Normal | 1580.08 ms | 7.17 ms | 1563.95 ms | 1545.98 ms | 7.5 MB | 5.8 KB | 354.38 µs cold, 458 ns warm; 3.10 ms as a whole process | 2.3 MB counted by Wax; 3.2 KB compiled |
| Luau (interpreter) | Normal | 1277.44 ms | 21.93 ms | 1260.40 ms | 1292.04 ms | 22.4 MB | 5.0 KB | 5.28 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 1481.85 ms | 15.40 ms | 1463.09 ms | 1434.81 ms | 13.8 MB | 5.0 KB | 2.64 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 566.84 ms | 6.11 ms | 556.80 ms | 546.55 ms | 19.2 MB | 5.0 KB | 2.48 ms as a whole process |  |

Wax takes 124% of Luau's interpreter's time here, for reference: D184 sets no goal.

## 1,000 patrolling scripts

Tests: loading, pausing, footprint. Each script is loaded from its own copy of the same text and paused in its patrol; then every one is resumed 100 times, and then a procedure of each is called 100 times. Purpose isolates pausing: one script, resumed 1000000 times. Each row is 10 whole processes. Loading is timed three ways: every script from a text of its own, so that nothing compiled is reused; every script from the same text, where Wax reuses what it compiled, and the other engines compile once and make each script from that; and every script from a compiled file of its own, a `.waxc` for Wax and `string.dump`'s bytecode, as `luajit -b` writes it, for LuaJIT (D171). Wax frees each script loaded from a text or a file of its own inside its timing, before loading the next.

| Engine | Kind | Load, each from its own text | Load, each from the same text | Load, each from a compiled file (D141) | Resume, each | Call, each | Memory, each script | Peak memory | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 70.47 µs (±8.94 µs, least 53.12 µs) | 20.76 µs (±5.89 µs, least 15.50 µs) | 9.06 µs (±3.70 µs, least 5.92 µs) | 19 ns (±0 ns, least 19 ns) | 38 ns (±0 ns, least 38 ns) | 512 B | 4.4 MB | counted by Wax |
| Luau (interpreter) | Purpose | 11.85 µs (±1.12 µs, least 10.12 µs) | 18.38 µs (±2.60 µs, least 17.00 µs) | ? | 42 ns (±1 ns, least 41 ns) | 21 ns (±4 ns, least 19 ns) | 3.0 KB | 4.9 MB | the engine's own heap |
| LuaJIT `-joff` | Purpose | 4.00 µs (±667 ns, least 3.00 µs) | 7.30 µs (±1.70 µs, least 5.00 µs) | 1.50 µs (±527 ns, least 1.00 µs) | 22 ns (±0 ns, least 21 ns) | 14 ns (±1 ns, least 13 ns) | 1.2 KB | 1.9 MB | the engine's own heap |
| LuaJIT (JIT) | Purpose | 4.00 µs (±816 ns, least 3.00 µs) | 6.20 µs (±632 ns, least 5.00 µs) | 1.40 µs (±516 ns, least 1.00 µs) | 13 ns (±0 ns, least 13 ns) | 0 ns (±0 ns, least 0 ns) | 1.2 KB | 2.2 MB | the engine's own heap |
| Node `--jitless` | Purpose | 32.31 µs (±6.56 µs, least 22.00 µs) | 40.47 µs (±2.71 µs, least 36.50 µs) | ? | 57 ns (±1 ns, least 56 ns) | 30 ns (±1 ns, least 29 ns) | 0 B | 46.0 MB | the engine's own heap |
| Node (JIT) | Purpose | 34.80 µs (±2.89 µs, least 26.67 µs) | 38.92 µs (±2.45 µs, least 35.58 µs) | ? | 9 ns (±0 ns, least 8 ns) | 2 ns (±0 ns, least 2 ns) | 0 B | 53.1 MB | the engine's own heap |
| Wax | Normal | 4.51 µs (±44 ns, least 4.46 µs) | 158 ns (±11 ns, least 144 ns) | 545 ns (±14 ns, least 529 ns) | 20 ns (±0 ns, least 20 ns) | 38 ns (±1 ns, least 37 ns) | 512 B | 10.3 MB | counted by Wax |
| Luau (interpreter) | Normal | 4.87 µs (±73 ns, least 4.76 µs) | 183 ns (±9 ns, least 174 ns) | ? | 34 ns (±1 ns, least 33 ns) | 18 ns (±1 ns, least 17 ns) | 2.0 KB | 6.3 MB | the engine's own heap |
| LuaJIT `-joff` | Normal | 1.79 µs (±14 ns, least 1.77 µs) | 180 ns (±3 ns, least 176 ns) | 280 ns (±4 ns, least 273 ns) | 28 ns (±1 ns, least 27 ns) | 16 ns (±3 ns, least 14 ns) | 1.0 KB | 5.2 MB | the engine's own heap |
| LuaJIT (JIT) | Normal | 1.82 µs (±16 ns, least 1.80 µs) | 360 ns (±11 ns, least 347 ns) | 515 ns (±17 ns, least 481 ns) | 95 ns (±2 ns, least 92 ns) | 103 ns (±3 ns, least 100 ns) | 1.0 KB | 6.1 MB | the engine's own heap |
| Node `--jitless` | Normal | 1.13 µs (±20 ns, least 1.10 µs) | 677 ns (±24 ns, least 642 ns) | ? | 50 ns (±1 ns, least 49 ns) | 24 ns (±0 ns, least 23 ns) | 643 B | 48.7 MB | the engine's own heap |
| Node (JIT) | Normal | 1.10 µs (±10 ns, least 1.09 µs) | 674 ns (±19 ns, least 637 ns) | ? | 22 ns (±0 ns, least 21 ns) | 7 ns (±1 ns, least 6 ns) | 643 B | 55.9 MB | the engine's own heap |
| Wax | Ceil.source | 4.81 µs (±528 ns, least 4.53 µs) | 165 ns (±17 ns, least 147 ns) | 550 ns (±16 ns, least 532 ns) | 20 ns (±0 ns, least 20 ns) | 38 ns (±1 ns, least 37 ns) | 512 B | 10.3 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.machine | 4.68 µs (±97 ns, least 4.55 µs) | 178 ns (±13 ns, least 153 ns) | 554 ns (±16 ns, least 524 ns) | 21 ns (±2 ns, least 20 ns) | 38 ns (±0 ns, least 38 ns) | 512 B | 10.3 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.program | 4.02 µs (±79 ns, least 3.91 µs) | 156 ns (±10 ns, least 145 ns) | 493 ns (±18 ns, least 461 ns) | 18 ns (±1 ns, least 17 ns) | 34 ns (±0 ns, least 34 ns) | 512 B | 10.1 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.machine.program | 3.93 µs (±52 ns, least 3.85 µs) | 160 ns (±12 ns, least 138 ns) | 479 ns (±17 ns, least 451 ns) | 17 ns (±0 ns, least 17 ns) | 35 ns (±0 ns, least 34 ns) | 512 B | 10.0 MB | counted by Wax; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 4.97 µs (±162 ns, least 4.73 µs) | 199 ns (±17 ns, least 179 ns) | ? | 35 ns (±1 ns, least 34 ns) | 18 ns (±0 ns, least 17 ns) | 2.0 KB | 6.2 MB | the engine's own heap; the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 1.87 µs (±44 ns, least 1.81 µs) | 189 ns (±12 ns, least 175 ns) | 305 ns (±15 ns, least 281 ns) | 28 ns (±1 ns, least 27 ns) | 15 ns (±2 ns, least 13 ns) | 1.0 KB | 5.2 MB | the engine's own heap; the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.90 µs (±61 ns, least 1.82 µs) | 384 ns (±37 ns, least 352 ns) | 502 ns (±113 ns, least 252 ns) | 102 ns (±1 ns, least 100 ns) | 112 ns (±11 ns, least 104 ns) | 1.0 KB | 6.1 MB | the engine's own heap; the Normal program stands in |
| Node `--jitless` | Ceil.source | 1.17 µs (±28 ns, least 1.13 µs) | 717 ns (±29 ns, least 675 ns) | ? | 53 ns (±1 ns, least 51 ns) | 25 ns (±2 ns, least 23 ns) | 643 B | 48.8 MB | the engine's own heap; the Normal program stands in |
| Node (JIT) | Ceil.source | 1.14 µs (±65 ns, least 1.06 µs) | 715 ns (±43 ns, least 649 ns) | ? | 22 ns (±1 ns, least 21 ns) | 7 ns (±0 ns, least 7 ns) | 643 B | 56.0 MB | the engine's own heap; the Normal program stands in |

## What Wax's checks cost (Purpose)

D58 asks for the cost of Wax's checks to be measured, not guessed. Each row runs a Normal program on a build of the VM with one kind of check left out. Those builds exist only for this table: a script never runs without its checks (D17).

| Benchmark | With every check | Without the-float-check |
|---|---|---|
| `fib(32)`, recursive | 32.18 ms | 33.82 ms (+5.1%) |
| n-body, 100,000 steps | 52.17 ms | 48.82 ms (-6.4%) |
| spectral-norm, size 200 | 18.29 ms | 18.39 ms (+0.5%) |
| fannkuch-redux, 9 | 101.41 ms | 100.59 ms (-0.8%) |
| word count, 500,000 words | 25.37 ms | 24.94 ms (-1.7%) |
| text building, 20,000 joins | 349.60 µs | 349.27 µs (-0.1%) |
| binary-trees, depth 14 | 101.17 ms | 98.47 ms (-2.7%) |

## The big number types against Python (D155, D159), Normal

Python's built-ins are the bar: `int` for `HugeWhole`, and `decimal` for `Decimal` (set to decimal128's rules) and `HugeDecimal` (with room for every digit, so it's exact). `gmpy2`, Python's binding to GMP, is shown for reference, with no target; it has no decimal type, so it runs the `HugeWhole` programs only. The `Float` row shows what exactness costs.

| Program | Wax mean | Wax deviation | Wax least | Wax peak memory | Python mean | Python least | `gmpy2` mean |
|---|---|---|---|---|---|---|---|
| `HugeWhole`: 3000 factorial, 9,131 digits | 1.37 ms | 15.32 µs | 1.35 ms | 3.8 MB | 1.60 ms | 1.58 ms | 317.81 µs |
| `HugeWhole`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.39 ms | 23.40 µs | 1.37 ms | 3.6 MB | 1.55 ms | 1.53 ms | 1.10 ms |
| `Decimal`: 1,000,000 prices summed with tax, then split three ways | 114.83 ms | 585.82 µs | 114.12 ms | 3.1 MB | 162.71 ms | 162.21 ms | – |
| `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 73.83 ms | 379.34 µs | 73.30 ms | 3.1 MB | 85.06 ms | 84.30 ms | – |
| `HugeDecimal`: 2,000 years of exact 5% interest, 4,048 digits | 445.39 µs | 13.11 µs | 422.79 µs | 3.6 MB | 901.72 µs | 861.46 µs | – |
| `HugeDecimal`: the money sums, kept exactly | 95.37 ms | 2.01 ms | 91.42 ms | 3.1 MB | 167.55 ms | 162.37 ms | – |
| the money sums in `Float`s, as a yardstick | 10.74 ms | 188.07 µs | 10.43 ms | 3.0 MB | – | – | – |

## Door calls through C (D136, D152), Purpose

A loop calling a host door 1,000,000 times, each call handing it two whole numbers it multiplies and adds to a total; the time is the best of seven runs, divided by the calls. Wax's door is written in C, through Wax's C API (`crates/wax-c/tests/api_test.c`), and in Rust, which the C API aims to match. `LuaJIT`'s is a C function registered with its C API, reading its numbers with `luaL_checkinteger`, as Wax's door checks their kinds (`bench/drivers/doors.luajit.c`). Luau's C library isn't installed here, so it has no row.

| Engine | Door written in | Each call | Notes |
|---|---|---|---|
| Wax | C | 13 ns | |
| Wax | Rust | 8 ns | |
| LuaJIT `-joff` | C | 7 ns | |
| LuaJIT (JIT) | C | 8 ns | |
