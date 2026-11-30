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
- **How busy the machine was** (load averages over 1, 5 and 15 minutes): `{ 2.14 2.09 2.02 }` before, `{ 1.46 1.49 1.71 }` after. Other sessions were working on this machine during the run.
- **Runs:** each row is one process; `run` is called once (the first run), twice more to warm up, then 10 times, timed. The warmed-up Node and Java rows warm up 30 times instead; the from-cold Node row not at all.
- **Peak memory** is the whole process's, as the system reports it. **Load** is how long loading the script takes: inside the process for Wax (cold, then warm, when Wax reuses what it compiled for the same text), and as a whole process that starts, loads and stops for every engine.
- **Kinds:** Purpose isolates one thing; Normal is written plainly; Ceil is tuned. `Ceil.source` runs the tuned program on the usual build. `Ceil.machine` builds Wax's VM for this exact CPU, `Ceil.program` builds it with a profile of the benchmarks' own run, and `Ceil.machine.program` does both; a script is never compiled for a CPU (D46), so those apply to the VM. Luau, LuaJIT, Node and Java are the installed builds in every kind.

## D57's goals, judged Normal against Normal (D58)

| Goal | Benchmark | Wax | Against | Verdict |
|---|---|---|---|---|
| 1. Faster than Luau's interpreter | `fib(32)`, recursive | 31.38 ms | 70.04 ms | **met**: Wax takes 45% of its time |
| 1. Faster than Luau's interpreter | n-body, 100,000 steps | 54.01 ms | 69.57 ms | **met**: Wax takes 78% of its time |
| 1. Faster than Luau's interpreter | spectral-norm, size 200 | 17.70 ms | 27.57 ms | **met**: Wax takes 64% of its time |
| 1. Faster than Luau's interpreter | fannkuch-redux, 9 | 97.45 ms | 208.81 ms | **met**: Wax takes 47% of its time |
| 1. Faster than Luau's interpreter | word count, 500,000 words | 24.61 ms | 29.69 ms | **met**: Wax takes 83% of its time |
| 1. Faster than Luau's interpreter | text building, 20,000 joins | 334.53 µs | 157.70 ms | **met**: Wax takes 0.2% of its time |
| 1. Faster than Luau's interpreter | binary-trees, depth 14 | 101.74 ms | 130.57 ms | **met**: Wax takes 78% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.27 ms | 3.52 ms | **met**: Wax takes 64% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, resuming each | 21 ns | 33 ns | **met**: Wax takes 63% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from the same text | 157 ns | 185 ns | **met**: Wax takes 85% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from a text of its own | 4.66 µs | 4.78 µs | **met**: Wax takes 98% of its time |
| 1. Faster than LuaJIT's interpreter | `fib(32)`, recursive | 31.38 ms | 33.42 ms | **met**: Wax takes 94% of its time |
| 1. Faster than LuaJIT's interpreter | n-body, 100,000 steps | 54.01 ms | 71.34 ms | **met**: Wax takes 76% of its time |
| 1. Faster than LuaJIT's interpreter | spectral-norm, size 200 | 17.70 ms | 45.17 ms | **met**: Wax takes 39% of its time |
| 1. Faster than LuaJIT's interpreter | fannkuch-redux, 9 | 97.45 ms | 144.74 ms | **met**: Wax takes 67% of its time |
| 1. Faster than LuaJIT's interpreter | word count, 500,000 words | 24.61 ms | 30.58 ms | **met**: Wax takes 80% of its time |
| 1. Faster than LuaJIT's interpreter | text building, 20,000 joins | 334.53 µs | 41.03 ms | **met**: Wax takes 0.8% of its time |
| 1. Faster than LuaJIT's interpreter | binary-trees, depth 14 | 101.74 ms | 127.05 ms | **met**: Wax takes 80% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.27 ms | 2.90 ms | **met**: Wax takes 78% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, resuming each | 21 ns | 27 ns | **met**: Wax takes 78% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from the same text | 157 ns | 177 ns | **met**: Wax takes 88% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from a text of its own | 4.66 µs | 1.75 µs | for reference, no target (D150) |
| D171, D176. Within twice LuaJIT loading its own bytecode | patrolling scripts, loading each from a compiled file of its own | 525 ns | 279 ns | **met**: Wax takes 188% of its time |
| D176. Loading the same compiled file again | patrolling scripts, each loaded from one `.waxc` file, reusing what was verified | 132 ns | | for reference, no target |
| D171. Checking a `.waxc` file's signature, once per file | patrolling scripts, loading each signed file of its own, signature checked | 38.97 µs | | for reference, no target |
| D152. A door call through C as fast as a Rust door | 1,000,000 door calls from a loop | 12 ns | a Rust door: 9 ns; LuaJIT's C API: 7 ns | an aim, no target: 1.4× a Rust door's time |
| D155. Faster than Python's built-ins | `HugeInt`: 3000 factorial, 9,131 digits | 1.31 ms | 1.56 ms | **met**: Wax takes 84% of its time |
| D155. Faster than Python's built-ins | `HugeInt`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.38 ms | 1.53 ms | **met**: Wax takes 90% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 prices summed with tax, then split three ways | 118.71 ms | 161.75 ms | **met**: Wax takes 73% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 67.75 ms | 83.15 ms | **met**: Wax takes 81% of its time |
| D155. Faster than Python's built-ins | `HugeDecimal`: 2,000 years of exact 5% interest, 4,048 digits | 391.32 µs | 888.82 µs | **met**: Wax takes 44% of its time |
| D155. Faster than Python's built-ins | `HugeDecimal`: the money sums, kept exactly | 78.54 ms | 160.39 ms | **met**: Wax takes 49% of its time |
| 2. Faster than V8 `--jitless` | `fib(32)`, recursive | 31.38 ms | 94.18 ms | **met**: Wax takes 33% of its time |
| 2. Faster than V8 `--jitless` | n-body, 100,000 steps | 54.01 ms | 173.56 ms | **met**: Wax takes 31% of its time |
| 2. Within twice V8 `--jitless` | word count, 500,000 words | 24.61 ms | 50.76 ms | **met**: Wax takes 48% of its time |
| 2. Within twice V8 `--jitless` | text building, 20,000 joins | 334.53 µs | 512.88 µs | **met**: Wax takes 65% of its time |
| 6. Pausing costs about as much as a call | patrolling scripts | resume 21 ns | host call 41 ns | **met** |
| 5. Thousands of scripts, each costing kilobytes | patrolling scripts | 512 B each, counted | | **met** |

Goal 3, full V8 with its JITs, has no target, nor has LuaJIT with its JIT (D142): their rows are in every table for reference. Loading a script from a text of its own is judged against Luau's interpreter alone, with LuaJIT's shown beside it (D150). Goal 7 holds for every number here: every check was on, except in the table that measures what the checks cost.

## Java's interpreter, for reference, Normal against Normal

HotSpot's bytecode interpreter alone (`java -Xint`), each program compiled by `javac` before it runs, with Luau's interpreter beside it. No goal is set against Java; these are measured only.

| Benchmark | Wax | Java `-Xint` | Luau (interpreter) | Wax's share of Java's time |
|---|---|---|---|---|
| `fib(32)`, recursive | 31.38 ms | 89.37 ms | 70.04 ms | 35% |
| n-body, 100,000 steps | 54.01 ms | 63.85 ms | 69.57 ms | 85% |
| spectral-norm, size 200 | 17.70 ms | 26.50 ms | 27.57 ms | 67% |
| fannkuch-redux, 9 | 97.45 ms | 126.81 ms | 208.81 ms | 77% |
| word count, 500,000 words | 24.61 ms | 791.71 ms | 29.69 ms | 3.1% |
| text building, 20,000 joins | 334.53 µs | 112.07 ms | 157.70 ms | 0.3% |
| binary-trees, depth 14 | 101.74 ms | 160.44 ms | 130.57 ms | 63% |

## `fib(32)`, recursive

Tests: calls. Purpose isolates calls alone: a procedure calling itself 1,000 deep, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 84.98 ms | 539.23 µs | 84.40 ms | 107.44 ms | 3.1 MB | 372 B | 985.13 µs cold, 541 ns warm; 2.73 ms as a whole process | 32.0 KB counted by Wax; 176 B compiled |
| Luau (interpreter) | Purpose | 194.93 ms | 431.45 µs | 194.07 ms | 194.58 ms | 4.8 MB | 339 B | 4.97 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 88.81 ms | 1.05 ms | 86.50 ms | 89.16 ms | 1.9 MB | 339 B | 2.35 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 43.73 ms | 182.13 µs | 43.40 ms | 45.46 ms | 2.3 MB | 339 B | 2.37 ms as a whole process |  |
| Node `--jitless` | Purpose | 318.41 ms | 268.95 µs | 317.96 ms | 317.51 ms | 43.3 MB | 362 B | 19.05 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 120.15 ms | 184.02 µs | 119.89 ms | 125.13 ms | 49.4 MB | 362 B | 18.09 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 119.40 ms | 216.88 µs | 119.08 ms | 120.57 ms | 49.4 MB | 362 B | 18.42 ms as a whole process |  |
| Java `-Xint` | Purpose | 206.41 ms | 1.13 ms | 205.36 ms | 206.57 ms | 38.6 MB | 373 B | 16.35 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 42.11 ms | 94.80 µs | 42.05 ms | 43.13 ms | 42.1 MB | 373 B | 16.55 ms as a whole process |  |
| Wax | Normal | 31.38 ms | 334.89 µs | 30.91 ms | 31.61 ms | 3.0 MB | 161 B | 90.79 µs cold, 208 ns warm; 2.54 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled |
| Luau (interpreter) | Normal | 70.04 ms | 232.98 µs | 69.53 ms | 71.60 ms | 4.8 MB | 143 B | 4.90 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 33.42 ms | 77.27 µs | 33.26 ms | 33.49 ms | 1.9 MB | 143 B | 2.53 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 6.90 ms | 17.57 µs | 6.87 ms | 7.08 ms | 2.2 MB | 143 B | 2.39 ms as a whole process |  |
| Node `--jitless` | Normal | 94.18 ms | 260.83 µs | 93.80 ms | 92.80 ms | 43.4 MB | 137 B | 18.09 ms as a whole process |  |
| Node (JIT), from cold | Normal | 9.60 ms | 528.02 µs | 9.31 ms | 10.01 ms | 48.7 MB | 137 B | 18.58 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 9.72 ms | 468.25 µs | 9.31 ms | 9.74 ms | 48.8 MB | 137 B | 18.45 ms as a whole process |  |
| Java `-Xint` | Normal | 89.37 ms | 366.25 µs | 88.59 ms | 89.70 ms | 38.5 MB | 153 B | 16.20 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 2.93 ms | 49.18 µs | 2.88 ms | 3.23 ms | 42.0 MB | 153 B | 16.93 ms as a whole process |  |
| Wax | Ceil.source | 31.43 ms | 542.83 µs | 30.70 ms | 31.15 ms | 3.0 MB | 161 B | 94.21 µs cold, 250 ns warm; 2.51 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 28.68 ms | 162.81 µs | 28.30 ms | 52.89 ms | 3.0 MB | 161 B | 1.18 ms cold, 625 ns warm; 2.59 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.program | 30.50 ms | 429.02 µs | 29.99 ms | 57.57 ms | 2.7 MB | 161 B | 724.92 µs cold, 500 ns warm; 2.51 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 31.23 ms | 506.06 µs | 30.15 ms | 53.08 ms | 2.6 MB | 161 B | 617.08 µs cold, 375 ns warm; 2.56 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 70.01 ms | 113.19 µs | 69.86 ms | 72.09 ms | 4.8 MB | 143 B | 4.85 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 33.60 ms | 81.74 µs | 33.49 ms | 33.60 ms | 1.9 MB | 143 B | 2.17 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 7.17 ms | 12.99 µs | 7.15 ms | 7.40 ms | 2.2 MB | 143 B | 2.35 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 92.87 ms | 566.06 µs | 92.05 ms | 94.44 ms | 43.5 MB | 137 B | 18.06 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 10.55 ms | 917.56 µs | 9.40 ms | 11.57 ms | 48.7 MB | 137 B | 18.07 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 9.81 ms | 600.13 µs | 9.29 ms | 11.28 ms | 48.8 MB | 137 B | 18.56 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 90.87 ms | 898.41 µs | 88.49 ms | 89.37 ms | 38.5 MB | 153 B | 16.06 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 2.90 ms | 45.43 µs | 2.88 ms | 3.20 ms | 41.9 MB | 153 B | 16.81 ms as a whole process | the Normal program stands in |

## n-body, 100,000 steps

Tests: float maths, records. Purpose isolates float maths on one record's fields, 5,000,000 times, with nothing called or allocated.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 52.44 ms | 348.83 µs | 51.80 ms | 52.62 ms | 3.1 MB | 533 B | 137.17 µs cold, 291 ns warm; 2.67 ms as a whole process | 512 B counted by Wax; 232 B compiled |
| Luau (interpreter) | Purpose | 91.42 ms | 385.25 µs | 90.72 ms | 90.28 ms | 4.8 MB | 433 B | 5.00 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 76.30 ms | 566.64 µs | 74.92 ms | 75.88 ms | 1.9 MB | 433 B | 2.44 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 6.55 ms | 95.25 µs | 6.39 ms | 6.62 ms | 2.1 MB | 433 B | 2.25 ms as a whole process |  |
| Node `--jitless` | Purpose | 243.38 ms | 234.85 µs | 242.95 ms | 244.33 ms | 46.6 MB | 460 B | 18.97 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 18.32 ms | 375.22 µs | 18.00 ms | 18.51 ms | 50.6 MB | 460 B | 17.83 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 18.04 ms | 149.99 µs | 17.90 ms | 18.25 ms | 50.5 MB | 460 B | 18.16 ms as a whole process |  |
| Java `-Xint` | Purpose | 95.69 ms | 868.64 µs | 94.81 ms | 95.76 ms | 38.6 MB | 522 B | 15.98 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 5.83 ms | 51.28 µs | 5.79 ms | 17.06 ms | 42.0 MB | 522 B | 16.93 ms as a whole process |  |
| Wax | Normal | 54.01 ms | 2.06 ms | 51.40 ms | 53.70 ms | 3.6 MB | 3.5 KB | 305.33 µs cold, 417 ns warm; 2.68 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Luau (interpreter) | Normal | 69.57 ms | 261.73 µs | 69.11 ms | 69.11 ms | 4.8 MB | 3.0 KB | 5.03 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 71.34 ms | 409.27 µs | 70.78 ms | 70.44 ms | 1.9 MB | 3.0 KB | 2.54 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 5.17 ms | 20.88 µs | 5.13 ms | 5.31 ms | 2.2 MB | 3.0 KB | 2.45 ms as a whole process |  |
| Node `--jitless` | Normal | 173.56 ms | 3.59 ms | 169.27 ms | 178.51 ms | 48.3 MB | 3.1 KB | 18.45 ms as a whole process |  |
| Node (JIT), from cold | Normal | 3.84 ms | 13.58 µs | 3.82 ms | 5.86 ms | 52.2 MB | 3.1 KB | 18.44 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 3.83 ms | 8.15 µs | 3.82 ms | 5.65 ms | 52.2 MB | 3.1 KB | 18.42 ms as a whole process |  |
| Java `-Xint` | Normal | 63.85 ms | 892.87 µs | 63.01 ms | 64.57 ms | 38.5 MB | 3.4 KB | 16.33 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 3.46 ms | 52.75 µs | 3.40 ms | 8.71 ms | 43.8 MB | 3.4 KB | 16.73 ms as a whole process |  |
| Wax | Ceil.source | 47.45 ms | 646.85 µs | 46.89 ms | 48.91 ms | 3.5 MB | 3.5 KB | 269.38 µs cold, 292 ns warm; 2.83 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.machine | 49.32 ms | 285.26 µs | 48.98 ms | 50.79 ms | 3.6 MB | 3.5 KB | 313.79 µs cold, 250 ns warm; 2.65 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.program | 41.18 ms | 464.47 µs | 40.49 ms | 42.23 ms | 3.2 MB | 3.5 KB | 297.25 µs cold, 250 ns warm; 2.72 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.machine.program | 41.06 ms | 359.39 µs | 40.67 ms | 41.65 ms | 3.2 MB | 3.5 KB | 315.21 µs cold, 209 ns warm; 2.82 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Luau (interpreter) | Ceil.source | 68.81 ms | 161.80 µs | 68.64 ms | 69.29 ms | 4.8 MB | 3.0 KB | 5.01 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 71.26 ms | 456.93 µs | 70.57 ms | 71.05 ms | 1.9 MB | 3.0 KB | 2.50 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 5.18 ms | 16.41 µs | 5.16 ms | 5.37 ms | 2.2 MB | 3.0 KB | 2.36 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 174.70 ms | 3.38 ms | 170.57 ms | 178.68 ms | 48.3 MB | 3.1 KB | 18.22 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 3.84 ms | 15.71 µs | 3.82 ms | 5.64 ms | 52.0 MB | 3.1 KB | 17.89 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 3.83 ms | 8.27 µs | 3.82 ms | 5.62 ms | 52.1 MB | 3.1 KB | 18.61 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 60.34 ms | 591.17 µs | 60.04 ms | 65.49 ms | 38.5 MB | 3.4 KB | 16.17 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 3.46 ms | 80.02 µs | 3.38 ms | 5.48 ms | 43.7 MB | 3.4 KB | 16.73 ms as a whole process | the Normal program stands in |

## spectral-norm, size 200

Tests: loops, arrays, floats. Purpose isolates a loop over a list of 1,000 floats, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 13.62 ms | 63.52 µs | 13.54 ms | 13.58 ms | 3.2 MB | 394 B | 121.46 µs cold, 333 ns warm; 2.68 ms as a whole process | 8.5 KB counted by Wax; 216 B compiled |
| Luau (interpreter) | Purpose | 44.80 ms | 270.54 µs | 44.49 ms | 44.57 ms | 4.8 MB | 366 B | 4.93 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 76.47 ms | 71.33 µs | 76.38 ms | 76.29 ms | 2.0 MB | 366 B | 2.41 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 22.01 ms | 57.81 µs | 21.93 ms | 22.22 ms | 2.2 MB | 366 B | 2.45 ms as a whole process |  |
| Node `--jitless` | Purpose | 366.26 ms | 6.08 ms | 360.91 ms | 372.18 ms | 48.8 MB | 398 B | 18.80 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 34.03 ms | 36.24 ms | 15.45 ms | 20.94 ms | 52.9 MB | 398 B | 18.17 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 14.26 ms | 60.42 µs | 14.17 ms | 20.23 ms | 55.4 MB | 398 B | 18.72 ms as a whole process |  |
| Java `-Xint` | Purpose | 74.61 ms | 656.89 µs | 73.87 ms | 73.79 ms | 38.7 MB | 426 B | 16.36 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 9.31 ms | 68.82 µs | 9.25 ms | 12.21 ms | 42.5 MB | 426 B | 16.83 ms as a whole process |  |
| Wax | Normal | 17.70 ms | 68.16 µs | 17.59 ms | 17.87 ms | 3.4 MB | 1.2 KB | 168.25 µs cold, 208 ns warm; 2.68 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled |
| Luau (interpreter) | Normal | 27.57 ms | 521.97 µs | 26.81 ms | 27.31 ms | 4.8 MB | 981 B | 5.00 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 45.17 ms | 898.34 µs | 44.12 ms | 44.67 ms | 2.0 MB | 981 B | 2.44 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 1.53 ms | 25.58 µs | 1.50 ms | 1.68 ms | 2.3 MB | 981 B | 2.17 ms as a whole process |  |
| Node `--jitless` | Normal | 63.55 ms | 346.34 µs | 63.28 ms | 64.18 ms | 48.5 MB | 1.0 KB | 18.17 ms as a whole process |  |
| Node (JIT), from cold | Normal | 1.60 ms | 148.85 µs | 1.49 ms | 3.63 ms | 52.9 MB | 1.0 KB | 18.08 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 1.61 ms | 23.50 µs | 1.59 ms | 3.72 ms | 52.9 MB | 1.0 KB | 18.30 ms as a whole process |  |
| Java `-Xint` | Normal | 26.50 ms | 288.88 µs | 25.96 ms | 26.61 ms | 39.4 MB | 1.1 KB | 16.20 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 675.13 µs | 49.23 µs | 653.67 µs | 4.57 ms | 44.8 MB | 1.1 KB | 16.74 ms as a whole process |  |
| Wax | Ceil.source | 18.85 ms | 278.37 µs | 18.17 ms | 18.50 ms | 3.4 MB | 1.2 KB | 174.33 µs cold, 292 ns warm; 2.59 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 17.26 ms | 224.12 µs | 16.93 ms | 17.51 ms | 3.3 MB | 1.2 KB | 159.75 µs cold, 333 ns warm; 2.52 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.program | 19.28 ms | 309.89 µs | 18.61 ms | 19.65 ms | 3.0 MB | 1.2 KB | 134.17 µs cold, 208 ns warm; 2.61 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 19.18 ms | 257.14 µs | 18.88 ms | 20.25 ms | 3.0 MB | 1.2 KB | 150.00 µs cold, 208 ns warm; 2.66 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 27.32 ms | 649.08 µs | 26.58 ms | 27.10 ms | 4.9 MB | 981 B | 4.97 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 45.53 ms | 939.43 µs | 43.93 ms | 45.94 ms | 2.0 MB | 981 B | 2.26 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.53 ms | 24.86 µs | 1.51 ms | 1.67 ms | 2.3 MB | 981 B | 2.37 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 64.89 ms | 248.49 µs | 64.54 ms | 63.64 ms | 48.7 MB | 1.0 KB | 18.62 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 1.60 ms | 134.82 µs | 1.47 ms | 3.30 ms | 52.9 MB | 1.0 KB | 18.18 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 1.62 ms | 19.04 µs | 1.58 ms | 3.24 ms | 52.8 MB | 1.0 KB | 18.21 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 27.21 ms | 322.80 µs | 26.73 ms | 27.17 ms | 39.3 MB | 1.1 KB | 16.28 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 674.71 µs | 48.16 µs | 652.83 µs | 4.42 ms | 44.8 MB | 1.1 KB | 16.96 ms as a whole process | the Normal program stands in |

## fannkuch-redux, 9

Tests: array shuffling, `Int` maths. Purpose isolates reversing a list of 16 integers in place, 1,000,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 76.24 ms | 242.87 µs | 75.89 ms | 77.36 ms | 3.1 MB | 594 B | 113.67 µs cold, 292 ns warm; 2.63 ms as a whole process | 688 B counted by Wax; 280 B compiled |
| Luau (interpreter) | Purpose | 88.22 ms | 1.63 ms | 85.86 ms | 88.74 ms | 4.8 MB | 518 B | 4.89 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 52.62 ms | 524.13 µs | 51.89 ms | 53.37 ms | 1.9 MB | 518 B | 2.44 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 6.15 ms | 42.44 µs | 6.11 ms | 6.17 ms | 2.2 MB | 518 B | 2.35 ms as a whole process |  |
| Node `--jitless` | Purpose | 143.28 ms | 534.84 µs | 142.72 ms | 147.37 ms | 43.5 MB | 563 B | 18.13 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 3.67 ms | 39.14 µs | 3.61 ms | 4.72 ms | 49.4 MB | 563 B | 17.97 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 3.64 ms | 42.60 µs | 3.61 ms | 4.42 ms | 49.4 MB | 563 B | 17.89 ms as a whole process |  |
| Java `-Xint` | Purpose | 86.77 ms | 1.39 ms | 84.36 ms | 86.78 ms | 38.5 MB | 573 B | 16.33 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 3.46 ms | 74.09 µs | 3.37 ms | 5.73 ms | 42.0 MB | 573 B | 16.97 ms as a whole process |  |
| Wax | Normal | 97.45 ms | 952.70 µs | 96.78 ms | 97.64 ms | 3.3 MB | 1.8 KB | 171.79 µs cold, 292 ns warm; 2.65 ms as a whole process | 984 B counted by Wax; 664 B compiled |
| Luau (interpreter) | Normal | 208.81 ms | 2.28 ms | 202.35 ms | 210.17 ms | 4.8 MB | 1.7 KB | 5.05 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 144.74 ms | 510.53 µs | 143.94 ms | 143.27 ms | 2.0 MB | 1.7 KB | 2.39 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 49.68 ms | 396.43 µs | 48.69 ms | 49.85 ms | 2.3 MB | 1.7 KB | 2.43 ms as a whole process |  |
| Node `--jitless` | Normal | 153.43 ms | 277.50 µs | 152.97 ms | 158.05 ms | 45.4 MB | 1.7 KB | 18.16 ms as a whole process |  |
| Node (JIT), from cold | Normal | 14.64 ms | 74.87 µs | 14.52 ms | 16.13 ms | 52.0 MB | 1.7 KB | 18.47 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 14.44 ms | 51.57 µs | 14.37 ms | 15.96 ms | 52.3 MB | 1.7 KB | 18.38 ms as a whole process |  |
| Java `-Xint` | Normal | 126.81 ms | 654.46 µs | 125.86 ms | 127.92 ms | 51.4 MB | 1.7 KB | 16.22 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 12.58 ms | 108.58 µs | 12.38 ms | 17.80 ms | 75.1 MB | 1.7 KB | 16.83 ms as a whole process |  |
| Wax | Ceil.source | 97.31 ms | 200.41 µs | 97.03 ms | 97.90 ms | 3.3 MB | 1.8 KB | 175.04 µs cold, 334 ns warm; 2.68 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 95.62 ms | 375.89 µs | 94.96 ms | 95.26 ms | 3.3 MB | 1.8 KB | 170.71 µs cold, 250 ns warm; 2.50 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.program | 104.69 ms | 163.36 µs | 104.44 ms | 105.19 ms | 3.0 MB | 1.8 KB | 144.67 µs cold, 208 ns warm; 2.53 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 104.75 ms | 241.05 µs | 104.28 ms | 104.97 ms | 3.0 MB | 1.8 KB | 136.71 µs cold, 208 ns warm; 2.54 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 208.68 ms | 2.44 ms | 201.82 ms | 210.07 ms | 4.8 MB | 1.7 KB | 5.00 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 144.53 ms | 282.44 µs | 144.02 ms | 143.51 ms | 2.0 MB | 1.7 KB | 2.27 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 48.90 ms | 517.81 µs | 48.11 ms | 49.05 ms | 2.3 MB | 1.7 KB | 2.50 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 156.08 ms | 391.24 µs | 155.66 ms | 157.40 ms | 45.5 MB | 1.7 KB | 18.30 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 14.47 ms | 107.51 µs | 14.20 ms | 15.97 ms | 52.2 MB | 1.7 KB | 18.48 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 15.17 ms | 375.68 µs | 14.50 ms | 16.06 ms | 52.3 MB | 1.7 KB | 18.76 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 125.37 ms | 498.57 µs | 124.75 ms | 127.53 ms | 51.3 MB | 1.7 KB | 16.05 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 12.51 ms | 148.52 µs | 12.25 ms | 18.20 ms | 82.1 MB | 1.7 KB | 16.99 ms as a whole process | the Normal program stands in |

## word count, 500,000 words

Tests: `Dict` and `Text`. Purpose isolates looking up and counting 1,000 text keys in a `Dict`, 5,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 57.21 ms | 1.18 ms | 55.37 ms | 57.34 ms | 3.7 MB | 527 B | 117.50 µs cold, 291 ns warm; 2.58 ms as a whole process | 162.0 KB counted by Wax; 328 B compiled |
| Luau (interpreter) | Purpose | 62.56 ms | 1.20 ms | 61.98 ms | 62.51 ms | 4.8 MB | 540 B | 4.96 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 31.44 ms | 2.00 ms | 28.42 ms | 32.29 ms | 2.2 MB | 540 B | 2.45 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 4.79 ms | 10.33 µs | 4.78 ms | 4.87 ms | 2.4 MB | 540 B | 2.33 ms as a whole process |  |
| Node `--jitless` | Purpose | 241.49 ms | 663.54 µs | 240.35 ms | 243.78 ms | 48.8 MB | 514 B | 18.06 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 84.49 ms | 23.33 ms | 62.85 ms | 88.37 ms | 52.7 MB | 514 B | 17.76 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 67.40 ms | 271.50 µs | 66.91 ms | 91.20 ms | 52.7 MB | 514 B | 17.84 ms as a whole process |  |
| Java `-Xint` | Purpose | 1914.87 ms | 5.93 ms | 1899.60 ms | 1907.96 ms | 53.8 MB | 588 B | 16.01 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 35.40 ms | 553.97 µs | 34.42 ms | 62.96 ms | 156.8 MB | 588 B | 16.68 ms as a whole process |  |
| Wax | Normal | 24.61 ms | 97.13 µs | 24.43 ms | 24.48 ms | 4.4 MB | 547 B | 125.71 µs cold, 333 ns warm; 2.71 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled |
| Luau (interpreter) | Normal | 29.69 ms | 157.26 µs | 29.34 ms | 29.90 ms | 6.0 MB | 478 B | 4.91 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 30.58 ms | 721.06 µs | 28.66 ms | 30.08 ms | 3.0 MB | 478 B | 2.38 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 12.36 ms | 617.86 µs | 11.24 ms | 13.36 ms | 3.4 MB | 478 B | 2.37 ms as a whole process |  |
| Node `--jitless` | Normal | 50.76 ms | 333.97 µs | 50.25 ms | 52.00 ms | 56.7 MB | 477 B | 17.96 ms as a whole process |  |
| Node (JIT), from cold | Normal | 34.51 ms | 221.20 µs | 34.23 ms | 35.12 ms | 62.7 MB | 477 B | 18.51 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 34.72 ms | 288.61 µs | 34.39 ms | 35.13 ms | 88.3 MB | 477 B | 18.15 ms as a whole process |  |
| Java `-Xint` | Normal | 791.71 ms | 997.24 µs | 790.15 ms | 800.54 ms | 54.2 MB | 527 B | 16.22 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 14.61 ms | 170.51 µs | 14.34 ms | 31.57 ms | 159.5 MB | 527 B | 16.72 ms as a whole process |  |
| Wax | Ceil.source | 24.49 ms | 50.90 µs | 24.43 ms | 24.52 ms | 4.4 MB | 547 B | 128.38 µs cold, 333 ns warm; 2.67 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 24.22 ms | 107.26 µs | 23.97 ms | 24.31 ms | 4.4 MB | 547 B | 121.71 µs cold, 417 ns warm; 2.53 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.program | 22.34 ms | 52.88 µs | 22.26 ms | 22.37 ms | 4.2 MB | 547 B | 116.75 µs cold, 250 ns warm; 2.60 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 22.19 ms | 73.01 µs | 22.03 ms | 22.27 ms | 4.1 MB | 547 B | 92.67 µs cold, 208 ns warm; 2.39 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 29.65 ms | 90.68 µs | 29.54 ms | 29.69 ms | 6.0 MB | 478 B | 4.85 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 30.84 ms | 485.66 µs | 30.29 ms | 30.04 ms | 3.0 MB | 478 B | 2.36 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 12.22 ms | 607.78 µs | 11.45 ms | 12.60 ms | 3.4 MB | 478 B | 2.38 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 50.81 ms | 132.42 µs | 50.63 ms | 51.86 ms | 56.7 MB | 477 B | 18.05 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 34.64 ms | 229.94 µs | 34.29 ms | 35.18 ms | 62.6 MB | 477 B | 18.27 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 36.20 ms | 471.48 µs | 35.50 ms | 35.40 ms | 88.0 MB | 477 B | 18.40 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 797.83 ms | 1.26 ms | 796.32 ms | 804.36 ms | 54.2 MB | 527 B | 16.17 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 14.60 ms | 134.74 µs | 14.46 ms | 31.75 ms | 159.6 MB | 527 B | 16.62 ms as a whole process | the Normal program stands in |

## text building, 20,000 joins

Tests: joining text many times. Purpose isolates one text growing by two characters, 30,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 292.03 µs | 4.95 µs | 287.67 µs | 317.33 µs | 3.4 MB | 216 B | 86.83 µs cold, 375 ns warm; 2.62 ms as a whole process | 64.6 KB counted by Wax; 96 B compiled |
| Luau (interpreter) | Purpose | 140.63 ms | 275.52 µs | 140.31 ms | 143.13 ms | 9.7 MB | 195 B | 4.87 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 32.05 ms | 142.53 µs | 31.79 ms | 31.11 ms | 3.5 MB | 195 B | 2.32 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 20.51 ms | 59.91 µs | 20.39 ms | 20.77 ms | 3.8 MB | 195 B | 2.47 ms as a whole process |  |
| Node `--jitless` | Purpose | 364.71 µs | 145.95 µs | 238.58 µs | 1.01 ms | 52.6 MB | 223 B | 18.35 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 215.32 µs | 138.17 µs | 89.58 µs | 899.50 µs | 57.9 MB | 223 B | 18.20 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 171.67 µs | 172.78 µs | 56.29 µs | 931.25 µs | 58.7 MB | 223 B | 19.21 ms as a whole process |  |
| Java `-Xint` | Purpose | 100.43 ms | 537.04 µs | 99.82 ms | 122.72 ms | 398.9 MB | 234 B | 16.10 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 26.06 ms | 240.87 µs | 25.77 ms | 51.48 ms | 1 GB | 234 B | 16.98 ms as a whole process |  |
| Wax | Normal | 334.53 µs | 1.39 µs | 332.54 µs | 363.17 µs | 3.6 MB | 186 B | 89.46 µs cold, 333 ns warm; 2.50 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled |
| Luau (interpreter) | Normal | 157.70 ms | 190.31 µs | 157.50 ms | 160.50 ms | 11.3 MB | 138 B | 4.90 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 41.03 ms | 155.82 µs | 40.83 ms | 41.18 ms | 4.8 MB | 138 B | 2.38 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 19.47 ms | 273.71 µs | 19.06 ms | 19.30 ms | 5.2 MB | 138 B | 2.39 ms as a whole process |  |
| Node `--jitless` | Normal | 512.88 µs | 343.36 µs | 262.38 µs | 1.10 ms | 61.6 MB | 155 B | 18.37 ms as a whole process |  |
| Node (JIT), from cold | Normal | 496.30 µs | 470.76 µs | 129.42 µs | 1.09 ms | 65.5 MB | 155 B | 18.69 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 280.77 µs | 318.54 µs | 132.96 µs | 1.02 ms | 69.6 MB | 155 B | 18.08 ms as a whole process |  |
| Java `-Xint` | Normal | 112.07 ms | 370.31 µs | 111.49 ms | 136.11 ms | 399.1 MB | 169 B | 15.91 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 31.99 ms | 245.30 µs | 31.69 ms | 64.38 ms | 1 GB | 169 B | 16.45 ms as a whole process |  |
| Wax | Ceil.source | 337.46 µs | 2.66 µs | 333.79 µs | 352.38 µs | 3.6 MB | 186 B | 95.96 µs cold, 292 ns warm; 2.42 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 338.52 µs | 2.70 µs | 334.50 µs | 361.58 µs | 3.6 MB | 186 B | 85.58 µs cold, 292 ns warm; 2.47 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.program | 283.22 µs | 3.42 µs | 279.46 µs | 302.42 µs | 3.2 MB | 186 B | 65.04 µs cold, 292 ns warm; 2.49 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 281.57 µs | 2.41 µs | 279.33 µs | 304.04 µs | 3.2 MB | 186 B | 73.33 µs cold, 208 ns warm; 2.40 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 158.06 ms | 259.20 µs | 157.62 ms | 160.61 ms | 11.8 MB | 138 B | 4.93 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 41.31 ms | 437.84 µs | 40.70 ms | 40.75 ms | 5.2 MB | 138 B | 2.36 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 19.35 ms | 81.20 µs | 19.23 ms | 19.98 ms | 5.1 MB | 138 B | 2.36 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 505.15 µs | 332.70 µs | 266.21 µs | 1.12 ms | 61.6 MB | 155 B | 18.45 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 482.86 µs | 468.22 µs | 122.21 µs | 1.02 ms | 65.4 MB | 155 B | 17.92 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 275.44 µs | 328.00 µs | 122.46 µs | 1.06 ms | 69.5 MB | 155 B | 18.83 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 10.90 ms | 132.25 µs | 10.75 ms | 11.04 ms | 42.6 MB | 322 B | 16.06 ms as a whole process |  |
| Java (JIT), warmed up | Ceil.source | 111.28 µs | 66.92 µs | 81.08 µs | 1.48 ms | 53.9 MB | 322 B | 16.87 ms as a whole process |  |

## binary-trees, depth 14

Tests: making and dropping heap values (joined by D72). Purpose isolates making and dropping a tree 10 deep, 2,000 times, never reading it.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 78.71 ms | 404.40 µs | 78.28 ms | 79.42 ms | 3.3 MB | 519 B | 121.21 µs cold, 250 ns warm; 2.57 ms as a whole process | 65.9 KB counted by Wax; 216 B compiled |
| Luau (interpreter) | Purpose | 92.81 ms | 255.40 µs | 92.46 ms | 92.98 ms | 4.8 MB | 411 B | 4.95 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 117.36 ms | 1.51 ms | 113.87 ms | 117.62 ms | 2.6 MB | 411 B | 2.40 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 93.05 ms | 1.66 ms | 90.71 ms | 93.71 ms | 2.9 MB | 411 B | 2.39 ms as a whole process |  |
| Node `--jitless` | Purpose | 75.13 ms | 201.29 µs | 74.76 ms | 77.98 ms | 59.8 MB | 444 B | 18.29 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 10.32 ms | 277.28 µs | 10.07 ms | 12.78 ms | 65.9 MB | 444 B | 18.60 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 10.37 ms | 624.47 µs | 9.96 ms | 12.89 ms | 114.9 MB | 444 B | 17.76 ms as a whole process |  |
| Java `-Xint` | Purpose | 147.06 ms | 706.30 µs | 145.14 ms | 147.19 ms | 70.1 MB | 595 B | 16.17 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 10.05 ms | 163.23 µs | 9.85 ms | 15.21 ms | 401.8 MB | 595 B | 16.49 ms as a whole process |  |
| Wax | Normal | 101.74 ms | 543.84 µs | 100.76 ms | 104.70 ms | 7.9 MB | 966 B | 144.54 µs cold, 292 ns warm; 2.74 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled |
| Luau (interpreter) | Normal | 130.57 ms | 751.59 µs | 129.15 ms | 130.81 ms | 41.4 MB | 799 B | 4.94 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 127.05 ms | 1.23 ms | 125.52 ms | 126.09 ms | 38.5 MB | 799 B | 2.42 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 81.46 ms | 957.93 µs | 80.49 ms | 80.36 ms | 44.3 MB | 799 B | 2.44 ms as a whole process |  |
| Node `--jitless` | Normal | 113.70 ms | 1.99 ms | 111.78 ms | 118.24 ms | 213.4 MB | 878 B | 18.28 ms as a whole process |  |
| Node (JIT), from cold | Normal | 14.06 ms | 878.73 µs | 13.26 ms | 16.86 ms | 129.8 MB | 878 B | 18.03 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 13.26 ms | 162.35 µs | 12.91 ms | 17.01 ms | 224.7 MB | 878 B | 17.82 ms as a whole process |  |
| Java `-Xint` | Normal | 160.44 ms | 401.57 µs | 159.99 ms | 164.15 ms | 86.8 MB | 1.0 KB | 15.88 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 9.63 ms | 178.94 µs | 9.47 ms | 17.17 ms | 518.7 MB | 1.0 KB | 16.68 ms as a whole process |  |
| Wax | Ceil.source | 101.69 ms | 1.06 ms | 100.42 ms | 103.57 ms | 7.9 MB | 966 B | 139.96 µs cold, 250 ns warm; 2.58 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 97.76 ms | 547.94 µs | 96.47 ms | 99.21 ms | 7.9 MB | 966 B | 141.38 µs cold, 250 ns warm; 2.59 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.program | 99.98 ms | 951.49 µs | 98.33 ms | 103.32 ms | 7.6 MB | 966 B | 121.75 µs cold, 208 ns warm; 2.64 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 101.42 ms | 421.45 µs | 100.58 ms | 102.51 ms | 7.6 MB | 966 B | 116.83 µs cold, 167 ns warm; 2.67 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 126.58 ms | 787.17 µs | 125.34 ms | 128.09 ms | 41.1 MB | 799 B | 5.10 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 126.56 ms | 934.38 µs | 124.98 ms | 126.81 ms | 41.6 MB | 799 B | 2.42 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 90.29 ms | 6.04 ms | 83.12 ms | 79.58 ms | 41.7 MB | 799 B | 2.51 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 115.03 ms | 1.86 ms | 113.51 ms | 115.91 ms | 213.5 MB | 878 B | 17.95 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 14.09 ms | 940.96 µs | 13.13 ms | 16.93 ms | 129.6 MB | 878 B | 18.58 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 13.21 ms | 35.40 µs | 13.16 ms | 16.87 ms | 224.1 MB | 878 B | 18.50 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 159.15 ms | 466.88 µs | 158.61 ms | 164.04 ms | 86.8 MB | 1.0 KB | 15.96 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 9.66 ms | 256.99 µs | 9.46 ms | 17.54 ms | 518.3 MB | 1.0 KB | 16.72 ms as a whole process | the Normal program stands in |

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
| Wax | Normal | 1067.81 ms | 1.23 ms | 1066.01 ms | 1034.30 ms | 7.0 MB | 5.8 KB | 358.42 µs cold, 500 ns warm; 2.88 ms as a whole process | 2.3 MB counted by Wax; 3.2 KB compiled |
| Luau (interpreter) | Normal | 1259.45 ms | 2.76 ms | 1254.69 ms | 1258.50 ms | 22.0 MB | 5.0 KB | 5.05 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 1445.25 ms | 12.49 ms | 1430.24 ms | 1418.05 ms | 14.3 MB | 5.0 KB | 2.48 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 572.55 ms | 5.88 ms | 560.10 ms | 584.96 ms | 19.3 MB | 5.0 KB | 2.53 ms as a whole process |  |

Wax takes 85% of Luau's interpreter's time here, for reference: D184 sets no goal.

## 1,000 patrolling scripts

Tests: loading, pausing, footprint. Each script is loaded from its own copy of the same text and paused in its patrol; then every one is resumed 100 times, and then a procedure of each is called 100 times. Purpose isolates pausing: one script, resumed 1000000 times. Each row is 10 whole processes. Loading is timed three ways: every script from a text of its own, so that nothing compiled is reused; every script from the same text, where Wax reuses what it compiled, and the other engines compile once and make each script from that; and every script from a compiled file of its own, a `.waxc` for Wax and `string.dump`'s bytecode, as `luajit -b` writes it, for LuaJIT (D171). Wax frees each script loaded from a text or a file of its own inside its timing, before loading the next.

| Engine | Kind | Load, each from its own text | Load, each from the same text | Load, each from a compiled file (D141) | Resume, each | Call, each | Memory, each script | Peak memory | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 58.96 µs (±7.99 µs, least 54.62 µs) | 15.18 µs (±1.64 µs, least 13.42 µs) | 11.53 µs (±10.68 µs, least 7.38 µs) | 20 ns (±0 ns, least 20 ns) | 41 ns (±0 ns, least 41 ns) | 512 B | 4.6 MB | counted by Wax |
| Luau (interpreter) | Purpose | 10.39 µs (±611 ns, least 9.25 µs) | 16.36 µs (±759 ns, least 15.42 µs) | ? | 41 ns (±1 ns, least 39 ns) | 21 ns (±1 ns, least 19 ns) | 3.0 KB | 4.8 MB | the engine's own heap |
| LuaJIT `-joff` | Purpose | 3.60 µs (±699 ns, least 3.00 µs) | 7.80 µs (±1.23 µs, least 6.00 µs) | 1.30 µs (±483 ns, least 1.00 µs) | 22 ns (±1 ns, least 20 ns) | 16 ns (±2 ns, least 13 ns) | 1.2 KB | 1.9 MB | the engine's own heap |
| LuaJIT (JIT) | Purpose | 3.30 µs (±675 ns, least 3.00 µs) | 7.30 µs (±1.57 µs, least 4.00 µs) | 1.10 µs (±316 ns, least 1.00 µs) | 13 ns (±0 ns, least 13 ns) | 0 ns (±0 ns, least 0 ns) | 1.2 KB | 2.2 MB | the engine's own heap |
| Node `--jitless` | Purpose | 34.34 µs (±5.06 µs, least 20.50 µs) | 60.91 µs (±73.36 µs, least 35.04 µs) | ? | 56 ns (±1 ns, least 54 ns) | 29 ns (±1 ns, least 29 ns) | 0 B | 45.9 MB | the engine's own heap |
| Node (JIT) | Purpose | 29.99 µs (±7.51 µs, least 18.50 µs) | 37.87 µs (±2.44 µs, least 34.58 µs) | ? | 8 ns (±0 ns, least 8 ns) | 2 ns (±0 ns, least 2 ns) | 0 B | 53.1 MB | the engine's own heap |
| Wax | Normal | 4.66 µs (±56 ns, least 4.59 µs) | 157 ns (±10 ns, least 141 ns) | 525 ns (±9 ns, least 509 ns) | 21 ns (±0 ns, least 21 ns) | 41 ns (±0 ns, least 41 ns) | 512 B | 10.0 MB | counted by Wax |
| Luau (interpreter) | Normal | 4.78 µs (±153 ns, least 4.60 µs) | 185 ns (±7 ns, least 174 ns) | ? | 33 ns (±1 ns, least 32 ns) | 17 ns (±0 ns, least 17 ns) | 2.0 KB | 6.3 MB | the engine's own heap |
| LuaJIT `-joff` | Normal | 1.75 µs (±11 ns, least 1.73 µs) | 177 ns (±6 ns, least 170 ns) | 279 ns (±7 ns, least 268 ns) | 27 ns (±1 ns, least 26 ns) | 16 ns (±4 ns, least 13 ns) | 1.0 KB | 5.2 MB | the engine's own heap |
| LuaJIT (JIT) | Normal | 1.77 µs (±18 ns, least 1.75 µs) | 339 ns (±10 ns, least 324 ns) | 448 ns (±106 ns, least 246 ns) | 90 ns (±3 ns, least 88 ns) | 104 ns (±13 ns, least 97 ns) | 1.0 KB | 6.0 MB | the engine's own heap |
| Node `--jitless` | Normal | 1.12 µs (±14 ns, least 1.10 µs) | 677 ns (±16 ns, least 643 ns) | ? | 50 ns (±1 ns, least 48 ns) | 23 ns (±1 ns, least 23 ns) | 643 B | 48.8 MB | the engine's own heap |
| Node (JIT) | Normal | 1.08 µs (±21 ns, least 1.06 µs) | 665 ns (±23 ns, least 631 ns) | ? | 21 ns (±1 ns, least 21 ns) | 6 ns (±1 ns, least 6 ns) | 643 B | 56.0 MB | the engine's own heap |
| Wax | Ceil.source | 4.67 µs (±59 ns, least 4.61 µs) | 153 ns (±6 ns, least 144 ns) | 528 ns (±6 ns, least 519 ns) | 21 ns (±0 ns, least 21 ns) | 41 ns (±0 ns, least 41 ns) | 512 B | 10.0 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.machine | 4.69 µs (±50 ns, least 4.61 µs) | 155 ns (±7 ns, least 146 ns) | 531 ns (±9 ns, least 519 ns) | 21 ns (±0 ns, least 21 ns) | 41 ns (±0 ns, least 41 ns) | 512 B | 10.0 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.program | 4.03 µs (±52 ns, least 3.97 µs) | 145 ns (±7 ns, least 135 ns) | 480 ns (±11 ns, least 455 ns) | 18 ns (±0 ns, least 17 ns) | 37 ns (±0 ns, least 37 ns) | 512 B | 9.7 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.machine.program | 4.01 µs (±45 ns, least 3.94 µs) | 142 ns (±7 ns, least 135 ns) | 478 ns (±12 ns, least 455 ns) | 18 ns (±0 ns, least 18 ns) | 37 ns (±0 ns, least 37 ns) | 512 B | 9.7 MB | counted by Wax; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 4.74 µs (±145 ns, least 4.59 µs) | 181 ns (±6 ns, least 170 ns) | ? | 34 ns (±1 ns, least 32 ns) | 17 ns (±1 ns, least 17 ns) | 2.0 KB | 6.3 MB | the engine's own heap; the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 1.75 µs (±12 ns, least 1.73 µs) | 176 ns (±7 ns, least 168 ns) | 276 ns (±4 ns, least 271 ns) | 27 ns (±0 ns, least 27 ns) | 15 ns (±1 ns, least 13 ns) | 1.0 KB | 5.2 MB | the engine's own heap; the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.79 µs (±25 ns, least 1.76 µs) | 355 ns (±36 ns, least 329 ns) | 502 ns (±19 ns, least 455 ns) | 89 ns (±2 ns, least 87 ns) | 99 ns (±3 ns, least 97 ns) | 1.0 KB | 6.1 MB | the engine's own heap; the Normal program stands in |
| Node `--jitless` | Ceil.source | 1.11 µs (±15 ns, least 1.08 µs) | 670 ns (±20 ns, least 647 ns) | ? | 50 ns (±1 ns, least 48 ns) | 23 ns (±0 ns, least 23 ns) | 643 B | 48.8 MB | the engine's own heap; the Normal program stands in |
| Node (JIT) | Ceil.source | 1.09 µs (±15 ns, least 1.06 µs) | 661 ns (±13 ns, least 642 ns) | ? | 22 ns (±1 ns, least 21 ns) | 6 ns (±1 ns, least 5 ns) | 643 B | 56.0 MB | the engine's own heap; the Normal program stands in |

## What Wax's checks cost (Purpose)

D58 asks for the cost of Wax's checks to be measured, not guessed. Each row runs a Normal program on a build of the VM with one kind of check left out. Those builds exist only for this table: a script never runs without its checks (D17).

| Benchmark | With every check | Without the-float-check |
|---|---|---|
| `fib(32)`, recursive | 31.44 ms | 31.69 ms (+0.8%) |
| n-body, 100,000 steps | 50.88 ms | 46.58 ms (-8.5%) |
| spectral-norm, size 200 | 18.00 ms | 16.65 ms (-7.5%) |
| fannkuch-redux, 9 | 97.16 ms | 95.68 ms (-1.5%) |
| word count, 500,000 words | 24.50 ms | 24.31 ms (-0.8%) |
| text building, 20,000 joins | 337.63 µs | 327.06 µs (-3.1%) |
| binary-trees, depth 14 | 101.92 ms | 102.06 ms (+0.1%) |

## The big number types, one operation at a time (Purpose)

The fixed set of the big-number speed job: each type's operations on numbers of each size, over and over, with the same programs in Wax (`bench/programs/bignum.TYPE.wax`), in Python (`bignum.TYPE.py`, with `int`, or `decimal` set to decimal128's rules for `Decimal` and with room for every digit for `HugeDecimal`) and, for `HugeInt`, in `gmpy2` for reference. Sizes are in digits; a `Decimal` holds 34 at most. Python is the bar; `gmpy2` has no target.

| Type | Operation | Digits | Wax mean | Wax least | Python mean | Python least | `gmpy2` mean | Wax's share of Python's time |
|---|---|---|---|---|---|---|---|---|
| `HugeInt` | adding | 18 | 86.47 ms | 85.76 ms | 46.09 ms | 45.53 ms | 58.78 ms | 188% |
| `HugeInt` | adding | 300 | 94.61 ms | 94.35 ms | 52.78 ms | 52.58 ms | 35.37 ms | 179% |
| `HugeInt` | adding | 3000 | 87.94 ms | 87.78 ms | 91.10 ms | 90.88 ms | 21.18 ms | 97% |
| `HugeInt` | multiplying | 18 | 87.55 ms | 86.74 ms | 83.61 ms | 82.68 ms | 74.53 ms | 105% |
| `HugeInt` | multiplying | 300 | 82.72 ms | 82.31 ms | 89.19 ms | 88.71 ms | 12.79 ms | 93% |
| `HugeInt` | multiplying | 3000 | 52.24 ms | 52.18 ms | 53.69 ms | 53.57 ms | 5.44 ms | 97% |
| `HugeInt` | dividing | 18 | 133.49 ms | 132.40 ms | 148.65 ms | 146.90 ms | 98.64 ms | 90% |
| `HugeInt` | dividing | 300 | 157.68 ms | 157.44 ms | 193.35 ms | 192.56 ms | 31.51 ms | 82% |
| `HugeInt` | dividing | 3000 | 126.00 ms | 125.78 ms | 128.74 ms | 128.61 ms | 12.26 ms | 98% |
| `HugeInt` | powers | 18 | 98.97 ms | 98.68 ms | 152.70 ms | 150.86 ms | 192.18 ms | 65% |
| `HugeInt` | powers | 300 | 39.13 ms | 38.74 ms | 39.49 ms | 39.16 ms | 13.68 ms | 99% |
| `HugeInt` | powers | 3000 | 21.98 ms | 21.51 ms | 17.11 ms | 16.79 ms | 2.30 ms | 128% |
| `HugeInt` | showing as text | 18 | 140.17 ms | 134.45 ms | 153.91 ms | 152.68 ms | 276.49 ms | 91% |
| `HugeInt` | showing as text | 300 | 136.82 ms | 136.42 ms | 113.40 ms | 113.16 ms | 69.13 ms | 121% |
| `HugeInt` | showing as text | 3000 | 79.07 ms | 78.97 ms | 122.54 ms | 122.13 ms | 15.36 ms | 65% |
| `Decimal` | adding | 6 | 61.35 ms | 61.12 ms | 62.69 ms | 62.15 ms | – | 98% |
| `Decimal` | adding | 34 | 63.01 ms | 61.96 ms | 67.45 ms | 66.08 ms | – | 93% |
| `Decimal` | multiplying | 6 | 30.70 ms | 30.51 ms | 34.54 ms | 34.39 ms | – | 89% |
| `Decimal` | multiplying | 34 | 54.90 ms | 54.42 ms | 51.39 ms | 48.18 ms | – | 107% |
| `Decimal` | dividing | 6 | 72.99 ms | 72.19 ms | 55.55 ms | 55.30 ms | – | 131% |
| `Decimal` | dividing | 34 | 84.65 ms | 84.48 ms | 113.97 ms | 111.89 ms | – | 74% |
| `Decimal` | powers | 6 | 82.75 ms | 81.38 ms | 102.22 ms | 101.38 ms | – | 81% |
| `Decimal` | powers | 34 | 194.05 ms | 193.69 ms | 182.16 ms | 180.83 ms | – | 107% |
| `Decimal` | showing as text | 6 | 40.00 ms | 39.36 ms | 42.08 ms | 41.37 ms | – | 95% |
| `Decimal` | showing as text | 34 | 69.44 ms | 66.19 ms | 68.83 ms | 68.60 ms | – | 101% |
| `HugeDecimal` | adding | 18 | 104.99 ms | 104.49 ms | 120.09 ms | 118.85 ms | – | 87% |
| `HugeDecimal` | adding | 300 | 106.24 ms | 105.70 ms | 95.12 ms | 94.74 ms | – | 112% |
| `HugeDecimal` | adding | 3000 | 90.04 ms | 89.94 ms | 68.83 ms | 68.61 ms | – | 131% |
| `HugeDecimal` | multiplying | 18 | 89.80 ms | 89.25 ms | 121.03 ms | 119.97 ms | – | 74% |
| `HugeDecimal` | multiplying | 300 | 84.24 ms | 83.84 ms | 98.64 ms | 97.62 ms | – | 85% |
| `HugeDecimal` | multiplying | 3000 | 52.50 ms | 52.08 ms | 144.94 ms | 144.54 ms | – | 36% |
| `HugeDecimal` | dividing | 18 | 279.48 ms | 277.10 ms | 366.14 ms | 345.25 ms | – | 76% |
| `HugeDecimal` | dividing | 300 | 186.57 ms | 186.12 ms | 1039.50 ms | 1026.28 ms | – | 18% |
| `HugeDecimal` | dividing | 3000 | 129.77 ms | 128.77 ms | 1149.70 ms | 1135.25 ms | – | 11% |
| `HugeDecimal` | powers | 18 | 103.54 ms | 102.30 ms | 350.52 ms | 346.29 ms | – | 30% |
| `HugeDecimal` | powers | 300 | 47.94 ms | 47.64 ms | 73.04 ms | 72.71 ms | – | 66% |
| `HugeDecimal` | powers | 3000 | 23.71 ms | 23.52 ms | 50.19 ms | 49.84 ms | – | 47% |
| `HugeDecimal` | showing as text | 18 | 204.97 ms | 203.43 ms | 200.27 ms | 199.11 ms | – | 102% |
| `HugeDecimal` | showing as text | 300 | 134.37 ms | 134.03 ms | 37.92 ms | 37.63 ms | – | 354% |
| `HugeDecimal` | showing as text | 3000 | 78.93 ms | 78.69 ms | 3.98 ms | 3.91 ms | – | 1983% |

## The big number types against Python (D155, D159), Normal

Python's built-ins are the bar: `int` for `HugeInt`, and `decimal` for `Decimal` (set to decimal128's rules) and `HugeDecimal` (with room for every digit, so it's exact). `gmpy2`, Python's binding to GMP, is shown for reference, with no target; it has no decimal type, so it runs the `HugeInt` programs only. The `Float` row shows what exactness costs.

| Program | Wax mean | Wax deviation | Wax least | Wax peak memory | Python mean | Python least | `gmpy2` mean |
|---|---|---|---|---|---|---|---|
| `HugeInt`: 3000 factorial, 9,131 digits | 1.31 ms | 26.68 µs | 1.25 ms | 3.6 MB | 1.56 ms | 1.51 ms | 298.91 µs |
| `HugeInt`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.38 ms | 7.25 µs | 1.37 ms | 3.7 MB | 1.53 ms | 1.51 ms | 1.09 ms |
| `Decimal`: 1,000,000 prices summed with tax, then split three ways | 118.71 ms | 705.86 µs | 117.74 ms | 3.2 MB | 161.75 ms | 161.12 ms | – |
| `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 67.75 ms | 288.10 µs | 67.32 ms | 3.2 MB | 83.15 ms | 82.62 ms | – |
| `HugeDecimal`: 2,000 years of exact 5% interest, 4,048 digits | 391.32 µs | 7.35 µs | 374.17 µs | 3.4 MB | 888.82 µs | 848.29 µs | – |
| `HugeDecimal`: the money sums, kept exactly | 78.54 ms | 2.18 ms | 74.36 ms | 3.2 MB | 160.39 ms | 159.96 ms | – |
| the money sums in `Float`s, as a yardstick | 10.38 ms | 274.21 µs | 9.92 ms | 3.1 MB | – | – | – |

## Door calls through C (D136, D152), Purpose

A loop calling a host door 1,000,000 times, each call handing it two integers it multiplies and adds to a total; the time is the best of seven runs, divided by the calls. Wax's door is written in C, through Wax's C API (`crates/wax-c/tests/api_test.c`), and in Rust, which the C API aims to match. `LuaJIT`'s is a C function registered with its C API, reading its numbers with `luaL_checkinteger`, as Wax's door checks their kinds (`bench/drivers/doors.luajit.c`). Luau's C library isn't installed here, so it has no row.

| Engine | Door written in | Each call | Notes |
|---|---|---|---|
| Wax | C | 12 ns | |
| Wax | Rust | 9 ns | |
| LuaJIT `-joff` | C | 7 ns | |
| LuaJIT (JIT) | C | 7 ns | |
