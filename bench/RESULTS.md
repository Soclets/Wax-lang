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
- **How busy the machine was** (load averages over 1, 5 and 15 minutes): `{ 2.23 2.32 2.12 }` before, `{ 2.08 2.30 2.19 }` after. Other sessions were working on this machine during the run.
- **Runs:** each row is one process; `run` is called once (the first run), twice more to warm up, then 10 times, timed. The warmed-up Node and Java rows warm up 30 times instead; the from-cold Node row not at all.
- **Peak memory** is the whole process's, as the system reports it. **Load** is how long loading the script takes: inside the process for Wax (cold, then warm, when Wax reuses what it compiled for the same text), and as a whole process that starts, loads and stops for every engine.
- **Kinds:** Purpose isolates one thing; Normal is written plainly; Ceil is tuned. `Ceil.source` runs the tuned program on the usual build. `Ceil.machine` builds Wax's VM for this exact CPU, `Ceil.program` builds it with a profile of the benchmarks' own run, and `Ceil.machine.program` does both; a script is never compiled for a CPU (D46), so those apply to the VM. Luau, LuaJIT, Node and Java are the installed builds in every kind.

## D57's goals, judged Normal against Normal (D58)

| Goal | Benchmark | Wax | Against | Verdict |
|---|---|---|---|---|
| 1. Faster than Luau's interpreter | `fib(32)`, recursive | 32.41 ms | 71.20 ms | **met**: Wax takes 46% of its time |
| 1. Faster than Luau's interpreter | n-body, 100,000 steps | 52.92 ms | 69.85 ms | **met**: Wax takes 76% of its time |
| 1. Faster than Luau's interpreter | spectral-norm, size 200 | 17.59 ms | 27.29 ms | **met**: Wax takes 64% of its time |
| 1. Faster than Luau's interpreter | fannkuch-redux, 9 | 99.17 ms | 211.58 ms | **met**: Wax takes 47% of its time |
| 1. Faster than Luau's interpreter | word count, 500,000 words | 24.49 ms | 29.96 ms | **met**: Wax takes 82% of its time |
| 1. Faster than Luau's interpreter | text building, 20,000 joins | 338.68 µs | 160.12 ms | **met**: Wax takes 0.2% of its time |
| 1. Faster than Luau's interpreter | binary-trees, depth 14 | 102.14 ms | 128.48 ms | **met**: Wax takes 79% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.18 ms | 3.66 ms | **met**: Wax takes 60% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, resuming each | 20 ns | 35 ns | **met**: Wax takes 58% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from the same text | 170 ns | 186 ns | **met**: Wax takes 92% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from a text of its own | 4.58 µs | 4.92 µs | **met**: Wax takes 93% of its time |
| 1. Faster than LuaJIT's interpreter | `fib(32)`, recursive | 32.41 ms | 34.04 ms | **met**: Wax takes 95% of its time |
| 1. Faster than LuaJIT's interpreter | n-body, 100,000 steps | 52.92 ms | 72.21 ms | **met**: Wax takes 73% of its time |
| 1. Faster than LuaJIT's interpreter | spectral-norm, size 200 | 17.59 ms | 46.93 ms | **met**: Wax takes 37% of its time |
| 1. Faster than LuaJIT's interpreter | fannkuch-redux, 9 | 99.17 ms | 148.10 ms | **met**: Wax takes 67% of its time |
| 1. Faster than LuaJIT's interpreter | word count, 500,000 words | 24.49 ms | 31.43 ms | **met**: Wax takes 78% of its time |
| 1. Faster than LuaJIT's interpreter | text building, 20,000 joins | 338.68 µs | 41.33 ms | **met**: Wax takes 0.8% of its time |
| 1. Faster than LuaJIT's interpreter | binary-trees, depth 14 | 102.14 ms | 128.60 ms | **met**: Wax takes 79% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.18 ms | 2.93 ms | **met**: Wax takes 74% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, resuming each | 20 ns | 27 ns | **met**: Wax takes 73% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from the same text | 170 ns | 181 ns | **met**: Wax takes 94% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from a text of its own | 4.58 µs | 1.81 µs | for reference, no target (D150) |
| D171, D176. Within twice LuaJIT loading its own bytecode | patrolling scripts, loading each from a compiled file of its own | 541 ns | 290 ns | **met**: Wax takes 187% of its time |
| D176. Loading the same compiled file again | patrolling scripts, each loaded from one `.waxc` file, reusing what was verified | 135 ns | | for reference, no target |
| D171. Checking a `.waxc` file's signature, once per file | patrolling scripts, loading each signed file of its own, signature checked | 40.41 µs | | for reference, no target |
| D152. A door call through C as fast as a Rust door | 1,000,000 door calls from a loop | 11 ns | a Rust door: 8 ns; LuaJIT's C API: 7 ns | an aim, no target: 1.4× a Rust door's time |
| D155. Faster than Python's built-ins | `HugeWhole`: 3000 factorial, 9,131 digits | 1.38 ms | 1.62 ms | **met**: Wax takes 85% of its time |
| D155. Faster than Python's built-ins | `HugeWhole`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.41 ms | 1.53 ms | **met**: Wax takes 92% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 prices summed with tax, then split three ways | 117.24 ms | 165.07 ms | **met**: Wax takes 71% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 72.64 ms | 83.85 ms | **met**: Wax takes 87% of its time |
| D155. Faster than Python's built-ins | `HugeDecimal`: 2,000 years of exact 5% interest, 4,048 digits | 441.58 µs | 906.63 µs | **met**: Wax takes 49% of its time |
| D155. Faster than Python's built-ins | `HugeDecimal`: the money sums, kept exactly | 94.64 ms | 170.70 ms | **met**: Wax takes 55% of its time |
| 2. Faster than V8 `--jitless` | `fib(32)`, recursive | 32.41 ms | 97.67 ms | **met**: Wax takes 33% of its time |
| 2. Faster than V8 `--jitless` | n-body, 100,000 steps | 52.92 ms | 192.45 ms | **met**: Wax takes 28% of its time |
| 2. Within twice V8 `--jitless` | word count, 500,000 words | 24.49 ms | 51.21 ms | **met**: Wax takes 48% of its time |
| 2. Within twice V8 `--jitless` | text building, 20,000 joins | 338.68 µs | 511.16 µs | **met**: Wax takes 66% of its time |
| 6. Pausing costs about as much as a call | patrolling scripts | resume 20 ns | host call 38 ns | **met** |
| 5. Thousands of scripts, each costing kilobytes | patrolling scripts | 512 B each, counted | | **met** |

Goal 3, full V8 with its JITs, has no target, nor has LuaJIT with its JIT (D142): their rows are in every table for reference. Loading a script from a text of its own is judged against Luau's interpreter alone, with LuaJIT's shown beside it (D150). Goal 7 holds for every number here: every check was on, except in the table that measures what the checks cost.

## Java's interpreter, for reference, Normal against Normal

HotSpot's bytecode interpreter alone (`java -Xint`), each program compiled by `javac` before it runs, with Luau's interpreter beside it. No goal is set against Java; these are measured only.

| Benchmark | Wax | Java `-Xint` | Luau (interpreter) | Wax's share of Java's time |
|---|---|---|---|---|
| `fib(32)`, recursive | 32.41 ms | 90.22 ms | 71.20 ms | 36% |
| n-body, 100,000 steps | 52.92 ms | 63.37 ms | 69.85 ms | 84% |
| spectral-norm, size 200 | 17.59 ms | 26.30 ms | 27.29 ms | 67% |
| fannkuch-redux, 9 | 99.17 ms | 127.62 ms | 211.58 ms | 78% |
| word count, 500,000 words | 24.49 ms | 808.48 ms | 29.96 ms | 3.0% |
| text building, 20,000 joins | 338.68 µs | 113.64 ms | 160.12 ms | 0.3% |
| binary-trees, depth 14 | 102.14 ms | 160.99 ms | 128.48 ms | 63% |

## The pandemic simulator's speed job of 2026-11-29: before and after

Means of processes, from the full runs at 38b6848 (before), 21bfbee (after the first two fixes) and 43ddf69 (with
D186 too), Wax against Luau's interpreter in the same run. The pandemic simulator (D184) has no goal; the six rows are
the last speed job's, kept no slower.

| Row | Kind | Before | After two fixes | With D186 |
|---|---|---|---|---|
| The pandemic simulator | Normal | 1,580.08 ms (124% of Luau's) | 1,183.79 ms (92%) | 1,086.86 ms (85%) |
| word count | Purpose | 60.18 ms | 61.11 ms | 60.80 ms |
| spectral-norm | Purpose | 13.87 ms | 13.81 ms | 13.90 ms |
| fannkuch-redux | Purpose | 82.99 ms | 80.88 ms | 82.49 ms |
| n-body | Normal | 53.97 ms | 51.57 ms | 52.92 ms |
| loading each from a text of its own | Purpose | 70.47 µs | 64.97 µs | 61.57 µs |
| a host's call | Normal | 38 ns | 38 ns | 38 ns |
| `fib(32)` | Normal | 32.04 ms | 31.95 ms | 32.41 ms |

What changed: comparing a value with a case that carries nothing is one instruction, and no comparison asks the
system for memory; small records, cases and lists reuse the room of ones freed before, charged exactly as new room
is; and, by D186, a name never read again lets go of its value early, so a record set through another name isn't
copied for it. The differences of 1% or so in the six rows are within what alternating runs of the builds show.

## `fib(32)`, recursive

Tests: calls. Purpose isolates calls alone: a procedure calling itself 1,000 deep, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 86.25 ms | 520.24 µs | 85.65 ms | 103.91 ms | 3.0 MB | 377 B | 904.08 µs cold, 417 ns warm; 2.63 ms as a whole process | 32.0 KB counted by Wax; 176 B compiled |
| Luau (interpreter) | Purpose | 196.57 ms | 794.02 µs | 195.48 ms | 198.07 ms | 4.9 MB | 339 B | 5.17 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 90.52 ms | 679.06 µs | 89.42 ms | 89.89 ms | 1.9 MB | 339 B | 2.51 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 44.31 ms | 247.40 µs | 43.94 ms | 45.97 ms | 2.3 MB | 339 B | 2.62 ms as a whole process |  |
| Node `--jitless` | Purpose | 322.64 ms | 2.11 ms | 320.46 ms | 320.03 ms | 43.7 MB | 362 B | 19.54 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 124.13 ms | 758.19 µs | 122.78 ms | 125.41 ms | 49.3 MB | 362 B | 19.12 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 123.27 ms | 1.38 ms | 121.42 ms | 124.37 ms | 49.4 MB | 362 B | 18.93 ms as a whole process |  |
| Java `-Xint` | Purpose | 206.64 ms | 1.01 ms | 204.71 ms | 209.31 ms | 38.6 MB | 373 B | 16.95 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 42.49 ms | 104.83 µs | 42.36 ms | 44.55 ms | 42.2 MB | 373 B | 17.53 ms as a whole process |  |
| Wax | Normal | 32.41 ms | 244.59 µs | 31.99 ms | 31.70 ms | 3.0 MB | 169 B | 115.25 µs cold, 209 ns warm; 2.72 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled |
| Luau (interpreter) | Normal | 71.20 ms | 510.83 µs | 70.35 ms | 72.11 ms | 4.8 MB | 143 B | 5.24 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 34.04 ms | 191.07 µs | 33.82 ms | 33.53 ms | 1.9 MB | 143 B | 2.48 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 7.06 ms | 28.27 µs | 7.02 ms | 7.36 ms | 2.2 MB | 143 B | 2.37 ms as a whole process |  |
| Node `--jitless` | Normal | 97.67 ms | 1.46 ms | 95.46 ms | 93.16 ms | 43.5 MB | 137 B | 19.72 ms as a whole process |  |
| Node (JIT), from cold | Normal | 9.68 ms | 387.40 µs | 9.43 ms | 12.49 ms | 48.7 MB | 137 B | 19.37 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 9.46 ms | 38.58 µs | 9.41 ms | 9.97 ms | 48.9 MB | 137 B | 19.59 ms as a whole process |  |
| Java `-Xint` | Normal | 90.22 ms | 1.25 ms | 87.86 ms | 89.13 ms | 38.5 MB | 153 B | 16.96 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 3.02 ms | 39.35 µs | 2.96 ms | 3.29 ms | 41.8 MB | 153 B | 18.22 ms as a whole process |  |
| Wax | Ceil.source | 31.79 ms | 270.57 µs | 31.32 ms | 32.14 ms | 3.0 MB | 169 B | 86.88 µs cold, 333 ns warm; 2.57 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 31.26 ms | 586.66 µs | 30.66 ms | 49.08 ms | 2.9 MB | 169 B | 935.71 µs cold, 417 ns warm; 2.64 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.program | 29.69 ms | 249.42 µs | 29.45 ms | 51.40 ms | 2.7 MB | 169 B | 858.50 µs cold, 750 ns warm; 2.49 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 32.79 ms | 648.85 µs | 31.69 ms | 52.73 ms | 2.7 MB | 169 B | 917.67 µs cold, 458 ns warm; 2.78 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 71.59 ms | 328.60 µs | 71.26 ms | 71.58 ms | 4.8 MB | 143 B | 5.26 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 33.77 ms | 95.94 µs | 33.56 ms | 33.84 ms | 1.9 MB | 143 B | 2.46 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 6.96 ms | 30.95 µs | 6.92 ms | 7.08 ms | 2.2 MB | 143 B | 2.24 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 94.63 ms | 1.12 ms | 93.38 ms | 94.49 ms | 43.4 MB | 137 B | 19.66 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 9.92 ms | 168.90 µs | 9.61 ms | 10.71 ms | 48.8 MB | 137 B | 18.52 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 9.49 ms | 122.83 µs | 9.40 ms | 10.75 ms | 48.7 MB | 137 B | 19.38 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 92.32 ms | 1.26 ms | 89.69 ms | 89.02 ms | 38.5 MB | 153 B | 19.25 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 2.91 ms | 90.01 µs | 2.78 ms | 3.26 ms | 41.9 MB | 153 B | 19.61 ms as a whole process | the Normal program stands in |

## n-body, 100,000 steps

Tests: float maths, records. Purpose isolates float maths on one record's fields, 5,000,000 times, with nothing called or allocated.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 49.25 ms | 277.86 µs | 48.80 ms | 48.95 ms | 3.0 MB | 532 B | 139.75 µs cold, 334 ns warm; 2.69 ms as a whole process | 512 B counted by Wax; 232 B compiled |
| Luau (interpreter) | Purpose | 92.74 ms | 1.04 ms | 91.43 ms | 92.84 ms | 4.8 MB | 433 B | 5.13 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 77.86 ms | 407.27 µs | 77.29 ms | 77.11 ms | 1.9 MB | 433 B | 2.60 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 6.88 ms | 29.50 µs | 6.85 ms | 6.94 ms | 2.1 MB | 433 B | 2.64 ms as a whole process |  |
| Node `--jitless` | Purpose | 247.40 ms | 2.89 ms | 241.64 ms | 250.01 ms | 46.6 MB | 460 B | 21.26 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 19.17 ms | 193.89 µs | 18.92 ms | 19.50 ms | 50.4 MB | 460 B | 20.37 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 19.24 ms | 227.72 µs | 18.88 ms | 19.46 ms | 50.5 MB | 460 B | 21.33 ms as a whole process |  |
| Java `-Xint` | Purpose | 99.32 ms | 1.33 ms | 97.84 ms | 99.24 ms | 38.5 MB | 522 B | 19.74 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 6.14 ms | 102.37 µs | 6.01 ms | 16.80 ms | 41.9 MB | 522 B | 20.25 ms as a whole process |  |
| Wax | Normal | 52.92 ms | 394.48 µs | 52.18 ms | 54.39 ms | 3.6 MB | 3.4 KB | 334.38 µs cold, 375 ns warm; 3.05 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Luau (interpreter) | Normal | 69.85 ms | 339.67 µs | 69.51 ms | 69.96 ms | 4.8 MB | 3.0 KB | 5.34 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 72.21 ms | 439.19 µs | 71.61 ms | 71.37 ms | 1.9 MB | 3.0 KB | 2.80 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 5.33 ms | 50.63 µs | 5.27 ms | 5.53 ms | 2.2 MB | 3.0 KB | 2.84 ms as a whole process |  |
| Node `--jitless` | Normal | 192.45 ms | 7.43 ms | 182.88 ms | 196.68 ms | 48.3 MB | 3.1 KB | 19.37 ms as a whole process |  |
| Node (JIT), from cold | Normal | 3.88 ms | 27.16 µs | 3.85 ms | 5.74 ms | 52.0 MB | 3.1 KB | 19.74 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 3.88 ms | 19.63 µs | 3.85 ms | 5.85 ms | 52.1 MB | 3.1 KB | 18.93 ms as a whole process |  |
| Java `-Xint` | Normal | 63.37 ms | 448.80 µs | 62.64 ms | 62.65 ms | 38.5 MB | 3.4 KB | 17.57 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 3.52 ms | 61.07 µs | 3.48 ms | 8.95 ms | 43.6 MB | 3.4 KB | 18.56 ms as a whole process |  |
| Wax | Ceil.source | 47.36 ms | 532.13 µs | 46.58 ms | 48.59 ms | 3.5 MB | 3.4 KB | 267.79 µs cold, 250 ns warm; 2.96 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.machine | 48.73 ms | 354.70 µs | 48.20 ms | 50.60 ms | 3.4 MB | 3.4 KB | 281.42 µs cold, 417 ns warm; 2.92 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.program | 39.78 ms | 280.65 µs | 39.32 ms | 39.75 ms | 3.1 MB | 3.4 KB | 270.71 µs cold, 250 ns warm; 2.75 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.machine.program | 39.34 ms | 325.28 µs | 38.78 ms | 39.63 ms | 3.1 MB | 3.4 KB | 286.50 µs cold, 209 ns warm; 3.01 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Luau (interpreter) | Ceil.source | 69.94 ms | 336.46 µs | 69.42 ms | 69.93 ms | 4.8 MB | 3.0 KB | 5.38 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 70.62 ms | 253.30 µs | 70.24 ms | 71.14 ms | 1.9 MB | 3.0 KB | 2.57 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 5.22 ms | 88.09 µs | 5.15 ms | 5.39 ms | 2.2 MB | 3.0 KB | 2.55 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 177.04 ms | 3.93 ms | 172.21 ms | 181.80 ms | 48.2 MB | 3.1 KB | 18.90 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 3.88 ms | 35.34 µs | 3.84 ms | 5.68 ms | 52.1 MB | 3.1 KB | 19.38 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 3.86 ms | 18.79 µs | 3.83 ms | 5.69 ms | 52.2 MB | 3.1 KB | 21.98 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 61.82 ms | 335.83 µs | 61.11 ms | 63.09 ms | 38.4 MB | 3.4 KB | 17.72 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 3.52 ms | 84.85 µs | 3.44 ms | 6.94 ms | 43.6 MB | 3.4 KB | 18.29 ms as a whole process | the Normal program stands in |

## spectral-norm, size 200

Tests: loops, arrays, floats. Purpose isolates a loop over a list of 1,000 floats, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 13.90 ms | 102.19 µs | 13.64 ms | 13.81 ms | 3.1 MB | 393 B | 102.50 µs cold, 292 ns warm; 2.69 ms as a whole process | 8.5 KB counted by Wax; 216 B compiled |
| Luau (interpreter) | Purpose | 45.86 ms | 254.89 µs | 45.54 ms | 45.69 ms | 4.8 MB | 366 B | 5.26 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 77.86 ms | 197.31 µs | 77.45 ms | 77.29 ms | 2.0 MB | 366 B | 2.34 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 23.46 ms | 214.69 µs | 23.16 ms | 23.54 ms | 2.2 MB | 366 B | 2.53 ms as a whole process |  |
| Node `--jitless` | Purpose | 379.72 ms | 9.65 ms | 371.56 ms | 388.43 ms | 48.8 MB | 398 B | 20.16 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 34.31 ms | 36.29 ms | 16.12 ms | 19.44 ms | 52.8 MB | 398 B | 20.92 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 15.84 ms | 200.85 µs | 15.49 ms | 22.01 ms | 55.5 MB | 398 B | 20.39 ms as a whole process |  |
| Java `-Xint` | Purpose | 75.65 ms | 805.01 µs | 74.49 ms | 75.34 ms | 38.6 MB | 426 B | 16.99 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 9.81 ms | 190.90 µs | 9.49 ms | 12.26 ms | 42.4 MB | 426 B | 17.61 ms as a whole process |  |
| Wax | Normal | 17.59 ms | 169.71 µs | 17.33 ms | 17.56 ms | 3.3 MB | 1.2 KB | 160.04 µs cold, 250 ns warm; 2.70 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled |
| Luau (interpreter) | Normal | 27.29 ms | 495.65 µs | 26.66 ms | 27.63 ms | 4.9 MB | 981 B | 5.09 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 46.93 ms | 377.80 µs | 46.18 ms | 46.74 ms | 2.0 MB | 981 B | 2.48 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 1.56 ms | 24.97 µs | 1.53 ms | 1.73 ms | 2.3 MB | 981 B | 2.57 ms as a whole process |  |
| Node `--jitless` | Normal | 63.31 ms | 839.57 µs | 62.46 ms | 64.27 ms | 48.5 MB | 1.0 KB | 19.61 ms as a whole process |  |
| Node (JIT), from cold | Normal | 1.62 ms | 218.65 µs | 1.46 ms | 3.32 ms | 52.8 MB | 1.0 KB | 18.96 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 1.69 ms | 11.49 µs | 1.67 ms | 3.18 ms | 53.0 MB | 1.0 KB | 18.46 ms as a whole process |  |
| Java `-Xint` | Normal | 26.30 ms | 209.10 µs | 25.88 ms | 26.82 ms | 39.3 MB | 1.1 KB | 17.62 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 687.99 µs | 48.19 µs | 655.88 µs | 4.54 ms | 44.7 MB | 1.1 KB | 17.56 ms as a whole process |  |
| Wax | Ceil.source | 17.48 ms | 83.98 µs | 17.34 ms | 17.63 ms | 3.2 MB | 1.2 KB | 157.71 µs cold, 333 ns warm; 2.73 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 18.61 ms | 321.81 µs | 18.27 ms | 18.29 ms | 3.2 MB | 1.2 KB | 163.42 µs cold, 334 ns warm; 2.44 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.program | 18.02 ms | 84.53 µs | 17.91 ms | 18.51 ms | 2.9 MB | 1.2 KB | 138.42 µs cold, 209 ns warm; 2.82 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 17.91 ms | 99.55 µs | 17.75 ms | 17.66 ms | 3.0 MB | 1.2 KB | 138.75 µs cold, 250 ns warm; 2.71 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 27.29 ms | 273.23 µs | 27.04 ms | 27.34 ms | 4.8 MB | 981 B | 5.21 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 43.77 ms | 558.37 µs | 43.27 ms | 43.91 ms | 2.0 MB | 981 B | 2.41 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.54 ms | 15.61 µs | 1.52 ms | 1.73 ms | 2.3 MB | 981 B | 2.42 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 64.87 ms | 763.37 µs | 64.08 ms | 64.46 ms | 48.6 MB | 1.0 KB | 18.90 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 1.61 ms | 194.11 µs | 1.49 ms | 3.29 ms | 53.0 MB | 1.0 KB | 19.43 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 1.66 ms | 18.93 µs | 1.63 ms | 3.55 ms | 53.0 MB | 1.0 KB | 19.44 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 27.46 ms | 269.45 µs | 27.23 ms | 27.44 ms | 39.3 MB | 1.1 KB | 16.95 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 678.32 µs | 46.76 µs | 657.04 µs | 4.45 ms | 44.8 MB | 1.1 KB | 17.54 ms as a whole process | the Normal program stands in |

## fannkuch-redux, 9

Tests: array shuffling, `Whole` maths. Purpose isolates reversing a list of 16 whole numbers in place, 1,000,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 82.49 ms | 603.71 µs | 81.66 ms | 82.39 ms | 3.0 MB | 596 B | 113.38 µs cold, 334 ns warm; 2.74 ms as a whole process | 688 B counted by Wax; 280 B compiled |
| Luau (interpreter) | Purpose | 88.78 ms | 955.59 µs | 87.33 ms | 91.93 ms | 4.8 MB | 523 B | 5.14 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 53.20 ms | 509.94 µs | 52.34 ms | 53.62 ms | 1.9 MB | 523 B | 2.71 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 6.25 ms | 32.18 µs | 6.21 ms | 6.33 ms | 2.2 MB | 523 B | 2.66 ms as a whole process |  |
| Node `--jitless` | Purpose | 147.77 ms | 1.50 ms | 144.68 ms | 150.97 ms | 43.5 MB | 568 B | 18.77 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 3.70 ms | 50.29 µs | 3.63 ms | 4.49 ms | 49.4 MB | 568 B | 20.07 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 3.66 ms | 29.73 µs | 3.63 ms | 4.48 ms | 49.6 MB | 568 B | 19.84 ms as a whole process |  |
| Java `-Xint` | Purpose | 88.62 ms | 1.71 ms | 85.15 ms | 87.98 ms | 38.5 MB | 578 B | 16.94 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 3.52 ms | 140.19 µs | 3.27 ms | 6.46 ms | 42.2 MB | 578 B | 17.80 ms as a whole process |  |
| Wax | Normal | 99.17 ms | 860.24 µs | 98.07 ms | 100.30 ms | 3.2 MB | 1.8 KB | 165.00 µs cold, 292 ns warm; 2.81 ms as a whole process | 984 B counted by Wax; 664 B compiled |
| Luau (interpreter) | Normal | 211.58 ms | 1.84 ms | 206.52 ms | 213.28 ms | 4.8 MB | 1.7 KB | 5.28 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 148.10 ms | 561.10 µs | 147.19 ms | 145.98 ms | 2.0 MB | 1.7 KB | 2.56 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 48.66 ms | 361.88 µs | 48.14 ms | 48.21 ms | 2.3 MB | 1.7 KB | 2.54 ms as a whole process |  |
| Node `--jitless` | Normal | 162.39 ms | 577.52 µs | 161.65 ms | 162.98 ms | 45.5 MB | 1.7 KB | 19.26 ms as a whole process |  |
| Node (JIT), from cold | Normal | 14.69 ms | 161.46 µs | 14.30 ms | 16.13 ms | 52.0 MB | 1.7 KB | 18.82 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 14.81 ms | 119.50 µs | 14.59 ms | 16.41 ms | 52.3 MB | 1.7 KB | 19.08 ms as a whole process |  |
| Java `-Xint` | Normal | 127.62 ms | 951.07 µs | 125.73 ms | 127.56 ms | 51.2 MB | 1.7 KB | 17.12 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 12.71 ms | 173.89 µs | 12.38 ms | 19.85 ms | 82.0 MB | 1.7 KB | 18.07 ms as a whole process |  |
| Wax | Ceil.source | 99.47 ms | 1.28 ms | 97.18 ms | 100.39 ms | 3.2 MB | 1.8 KB | 164.00 µs cold, 333 ns warm; 2.76 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 102.74 ms | 389.23 µs | 102.20 ms | 101.02 ms | 3.2 MB | 1.8 KB | 158.75 µs cold, 208 ns warm; 2.74 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.program | 98.26 ms | 274.70 µs | 97.83 ms | 98.75 ms | 3.0 MB | 1.8 KB | 153.96 µs cold, 417 ns warm; 2.81 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 96.99 ms | 355.45 µs | 96.40 ms | 97.01 ms | 3.0 MB | 1.8 KB | 156.04 µs cold, 208 ns warm; 2.79 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 213.58 ms | 2.58 ms | 208.10 ms | 214.83 ms | 4.8 MB | 1.7 KB | 5.19 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 147.92 ms | 1.14 ms | 145.44 ms | 146.40 ms | 2.0 MB | 1.7 KB | 2.69 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 48.29 ms | 368.88 µs | 47.83 ms | 48.40 ms | 2.3 MB | 1.7 KB | 2.50 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 158.16 ms | 479.86 µs | 157.53 ms | 160.65 ms | 45.5 MB | 1.7 KB | 19.17 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 14.13 ms | 115.60 µs | 13.97 ms | 15.79 ms | 52.0 MB | 1.7 KB | 19.80 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 14.15 ms | 66.09 µs | 14.07 ms | 16.15 ms | 52.3 MB | 1.7 KB | 19.62 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 124.82 ms | 767.70 µs | 123.60 ms | 125.47 ms | 51.2 MB | 1.7 KB | 17.20 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 12.78 ms | 177.83 µs | 12.41 ms | 19.77 ms | 84.5 MB | 1.7 KB | 17.80 ms as a whole process | the Normal program stands in |

## word count, 500,000 words

Tests: `Dict` and `Text`. Purpose isolates looking up and counting 1,000 text keys in a `Dict`, 5,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 60.80 ms | 1.23 ms | 58.90 ms | 60.22 ms | 3.6 MB | 533 B | 114.42 µs cold, 417 ns warm; 2.90 ms as a whole process | 162.0 KB counted by Wax; 328 B compiled |
| Luau (interpreter) | Purpose | 62.69 ms | 169.10 µs | 62.53 ms | 62.87 ms | 4.9 MB | 540 B | 5.23 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 28.33 ms | 110.78 µs | 28.17 ms | 30.03 ms | 2.2 MB | 540 B | 2.50 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 4.65 ms | 30.71 µs | 4.60 ms | 4.81 ms | 2.4 MB | 540 B | 2.45 ms as a whole process |  |
| Node `--jitless` | Purpose | 241.26 ms | 1.21 ms | 238.68 ms | 243.32 ms | 48.8 MB | 514 B | 18.82 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 88.60 ms | 24.24 ms | 67.27 ms | 90.93 ms | 52.8 MB | 514 B | 20.10 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 65.81 ms | 407.95 µs | 65.34 ms | 89.95 ms | 52.6 MB | 514 B | 18.96 ms as a whole process |  |
| Java `-Xint` | Purpose | 1937.52 ms | 22.43 ms | 1914.05 ms | 1949.20 ms | 53.8 MB | 588 B | 16.93 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 35.61 ms | 488.50 µs | 34.91 ms | 62.48 ms | 156.8 MB | 588 B | 17.68 ms as a whole process |  |
| Wax | Normal | 24.49 ms | 63.84 µs | 24.41 ms | 24.55 ms | 4.3 MB | 538 B | 121.67 µs cold, 375 ns warm; 2.52 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled |
| Luau (interpreter) | Normal | 29.96 ms | 95.27 µs | 29.79 ms | 30.01 ms | 6.0 MB | 478 B | 5.28 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 31.43 ms | 918.41 µs | 29.28 ms | 29.72 ms | 3.0 MB | 478 B | 2.53 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 12.15 ms | 386.53 µs | 11.72 ms | 12.17 ms | 3.4 MB | 478 B | 2.47 ms as a whole process |  |
| Node `--jitless` | Normal | 51.21 ms | 267.78 µs | 50.71 ms | 52.35 ms | 56.5 MB | 477 B | 19.13 ms as a whole process |  |
| Node (JIT), from cold | Normal | 35.57 ms | 254.58 µs | 35.25 ms | 36.20 ms | 62.6 MB | 477 B | 18.53 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 35.60 ms | 227.34 µs | 35.22 ms | 36.04 ms | 88.4 MB | 477 B | 18.78 ms as a whole process |  |
| Java `-Xint` | Normal | 808.48 ms | 3.85 ms | 801.96 ms | 823.72 ms | 54.1 MB | 527 B | 16.65 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 15.03 ms | 725.60 µs | 14.47 ms | 31.96 ms | 159.3 MB | 527 B | 18.30 ms as a whole process |  |
| Wax | Ceil.source | 24.42 ms | 159.52 µs | 24.21 ms | 24.41 ms | 4.3 MB | 538 B | 118.42 µs cold, 292 ns warm; 2.74 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 25.06 ms | 116.15 µs | 24.87 ms | 24.66 ms | 4.2 MB | 538 B | 125.12 µs cold, 292 ns warm; 2.61 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.program | 23.23 ms | 238.04 µs | 22.87 ms | 23.17 ms | 4.2 MB | 538 B | 93.83 µs cold, 291 ns warm; 2.68 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 22.02 ms | 228.67 µs | 21.71 ms | 22.07 ms | 4.1 MB | 538 B | 92.38 µs cold, 250 ns warm; 2.72 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 30.16 ms | 230.42 µs | 29.86 ms | 30.35 ms | 6.0 MB | 478 B | 4.98 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 32.27 ms | 478.34 µs | 31.53 ms | 31.61 ms | 3.0 MB | 478 B | 2.44 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 12.49 ms | 709.07 µs | 11.82 ms | 13.57 ms | 3.4 MB | 478 B | 2.47 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 51.69 ms | 253.07 µs | 51.26 ms | 52.50 ms | 56.5 MB | 477 B | 18.22 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 35.30 ms | 394.11 µs | 34.80 ms | 35.77 ms | 62.7 MB | 477 B | 19.17 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 35.19 ms | 311.77 µs | 34.83 ms | 35.78 ms | 88.4 MB | 477 B | 18.85 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 802.81 ms | 3.75 ms | 798.54 ms | 821.11 ms | 54.1 MB | 527 B | 16.70 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 15.01 ms | 209.51 µs | 14.74 ms | 32.03 ms | 159.1 MB | 527 B | 18.16 ms as a whole process | the Normal program stands in |

## text building, 20,000 joins

Tests: joining text many times. Purpose isolates one text growing by two characters, 30,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 308.06 µs | 6.10 µs | 298.50 µs | 338.33 µs | 3.3 MB | 215 B | 81.21 µs cold, 458 ns warm; 2.57 ms as a whole process | 64.6 KB counted by Wax; 96 B compiled |
| Luau (interpreter) | Purpose | 144.32 ms | 498.84 µs | 143.52 ms | 145.15 ms | 9.7 MB | 195 B | 5.16 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 32.75 ms | 257.29 µs | 32.47 ms | 31.37 ms | 3.6 MB | 195 B | 2.47 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 20.98 ms | 362.02 µs | 20.58 ms | 21.07 ms | 3.8 MB | 195 B | 2.49 ms as a whole process |  |
| Node `--jitless` | Purpose | 367.89 µs | 145.10 µs | 246.79 µs | 993.46 µs | 52.6 MB | 223 B | 19.59 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 222.23 µs | 149.27 µs | 84.92 µs | 921.42 µs | 58.0 MB | 223 B | 19.03 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 173.04 µs | 164.73 µs | 62.88 µs | 918.75 µs | 58.6 MB | 223 B | 19.50 ms as a whole process |  |
| Java `-Xint` | Purpose | 101.66 ms | 321.22 µs | 101.27 ms | 124.23 ms | 398.9 MB | 234 B | 16.77 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 26.24 ms | 261.95 µs | 25.93 ms | 50.83 ms | 1 GB | 234 B | 17.26 ms as a whole process |  |
| Wax | Normal | 338.68 µs | 2.90 µs | 335.21 µs | 365.83 µs | 3.5 MB | 182 B | 86.96 µs cold, 334 ns warm; 2.54 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled |
| Luau (interpreter) | Normal | 160.12 ms | 624.92 µs | 159.21 ms | 162.80 ms | 11.8 MB | 138 B | 5.05 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 41.33 ms | 187.17 µs | 41.02 ms | 41.79 ms | 4.9 MB | 138 B | 2.43 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 19.18 ms | 160.28 µs | 18.97 ms | 20.15 ms | 5.2 MB | 138 B | 2.45 ms as a whole process |  |
| Node `--jitless` | Normal | 511.16 µs | 338.56 µs | 280.04 µs | 1.10 ms | 61.6 MB | 155 B | 18.19 ms as a whole process |  |
| Node (JIT), from cold | Normal | 493.70 µs | 470.61 µs | 125.46 µs | 1.05 ms | 65.4 MB | 155 B | 18.35 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 273.40 µs | 321.24 µs | 124.12 µs | 1.06 ms | 69.3 MB | 155 B | 18.31 ms as a whole process |  |
| Java `-Xint` | Normal | 113.64 ms | 111.77 µs | 113.40 ms | 136.88 ms | 399.2 MB | 169 B | 16.72 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 32.41 ms | 202.14 µs | 32.16 ms | 59.13 ms | 1 GB | 169 B | 17.33 ms as a whole process |  |
| Wax | Ceil.source | 350.35 µs | 5.92 µs | 341.88 µs | 369.04 µs | 3.5 MB | 182 B | 91.83 µs cold, 375 ns warm; 2.71 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 346.97 µs | 5.38 µs | 337.42 µs | 377.38 µs | 3.4 MB | 182 B | 83.88 µs cold, 416 ns warm; 2.57 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.program | 285.27 µs | 6.49 µs | 279.50 µs | 303.75 µs | 3.2 MB | 182 B | 60.29 µs cold, 291 ns warm; 2.57 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 292.65 µs | 5.84 µs | 286.38 µs | 318.79 µs | 3.3 MB | 182 B | 65.33 µs cold, 292 ns warm; 2.53 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 159.45 ms | 121.63 µs | 159.27 ms | 162.38 ms | 11.3 MB | 138 B | 5.08 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 41.96 ms | 428.41 µs | 41.19 ms | 41.82 ms | 4.9 MB | 138 B | 2.37 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 19.42 ms | 302.90 µs | 18.89 ms | 20.14 ms | 5.3 MB | 138 B | 2.28 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 508.80 µs | 338.47 µs | 263.21 µs | 1.12 ms | 61.5 MB | 155 B | 18.87 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 484.19 µs | 470.49 µs | 129.04 µs | 1.05 ms | 65.4 MB | 155 B | 18.80 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 271.09 µs | 314.44 µs | 125.25 µs | 1.02 ms | 69.5 MB | 155 B | 18.68 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 11.04 ms | 169.62 µs | 10.91 ms | 11.18 ms | 42.6 MB | 322 B | 16.75 ms as a whole process |  |
| Java (JIT), warmed up | Ceil.source | 113.36 µs | 68.63 µs | 85.25 µs | 1.53 ms | 53.8 MB | 322 B | 17.84 ms as a whole process |  |

## binary-trees, depth 14

Tests: making and dropping heap values (joined by D72). Purpose isolates making and dropping a tree 10 deep, 2,000 times, never reading it.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 81.76 ms | 447.30 µs | 80.85 ms | 84.34 ms | 3.2 MB | 519 B | 106.54 µs cold, 333 ns warm; 2.68 ms as a whole process | 65.9 KB counted by Wax; 216 B compiled |
| Luau (interpreter) | Purpose | 93.92 ms | 485.78 µs | 93.12 ms | 95.40 ms | 4.9 MB | 411 B | 5.02 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 120.28 ms | 1.34 ms | 116.77 ms | 119.23 ms | 2.6 MB | 411 B | 2.40 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 95.63 ms | 573.09 µs | 95.02 ms | 93.58 ms | 2.9 MB | 411 B | 2.61 ms as a whole process |  |
| Node `--jitless` | Purpose | 77.20 ms | 644.76 µs | 76.04 ms | 80.13 ms | 59.8 MB | 444 B | 18.70 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 10.63 ms | 390.35 µs | 10.29 ms | 13.25 ms | 66.0 MB | 444 B | 19.07 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 10.47 ms | 742.79 µs | 10.03 ms | 13.07 ms | 115.0 MB | 444 B | 19.24 ms as a whole process |  |
| Java `-Xint` | Purpose | 149.04 ms | 487.56 µs | 148.57 ms | 150.39 ms | 70.1 MB | 595 B | 17.52 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 10.37 ms | 203.20 µs | 10.17 ms | 15.54 ms | 401.7 MB | 595 B | 17.38 ms as a whole process |  |
| Wax | Normal | 102.14 ms | 360.70 µs | 101.45 ms | 104.88 ms | 7.8 MB | 956 B | 147.50 µs cold, 334 ns warm; 2.71 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled |
| Luau (interpreter) | Normal | 128.48 ms | 1.63 ms | 125.44 ms | 131.93 ms | 41.0 MB | 799 B | 5.05 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 128.60 ms | 1.25 ms | 126.67 ms | 126.58 ms | 41.2 MB | 799 B | 2.46 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 81.41 ms | 986.39 µs | 79.51 ms | 80.94 ms | 39.3 MB | 799 B | 2.49 ms as a whole process |  |
| Node `--jitless` | Normal | 117.21 ms | 2.35 ms | 114.71 ms | 117.53 ms | 213.5 MB | 878 B | 18.70 ms as a whole process |  |
| Node (JIT), from cold | Normal | 14.22 ms | 912.60 µs | 13.20 ms | 17.05 ms | 129.8 MB | 878 B | 18.55 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 13.67 ms | 573.93 µs | 13.30 ms | 16.96 ms | 223.6 MB | 878 B | 19.00 ms as a whole process |  |
| Java `-Xint` | Normal | 160.99 ms | 1.70 ms | 157.98 ms | 164.78 ms | 86.9 MB | 1.0 KB | 18.40 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 9.80 ms | 250.68 µs | 9.58 ms | 17.47 ms | 518.6 MB | 1.0 KB | 18.64 ms as a whole process |  |
| Wax | Ceil.source | 103.57 ms | 738.40 µs | 102.01 ms | 104.61 ms | 7.8 MB | 956 B | 138.33 µs cold, 292 ns warm; 2.73 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 99.42 ms | 779.52 µs | 98.08 ms | 100.87 ms | 7.8 MB | 956 B | 138.71 µs cold, 291 ns warm; 2.79 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.program | 97.29 ms | 1.07 ms | 95.83 ms | 98.29 ms | 7.5 MB | 956 B | 110.46 µs cold, 291 ns warm; 2.69 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 94.27 ms | 709.17 µs | 93.01 ms | 98.59 ms | 7.6 MB | 956 B | 113.92 µs cold, 83 ns warm; 2.77 ms as a whole process | 3.0 MB counted by Wax; 608 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 132.08 ms | 1.00 ms | 129.69 ms | 130.67 ms | 40.9 MB | 799 B | 5.13 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 127.20 ms | 1.21 ms | 125.00 ms | 126.22 ms | 42.0 MB | 799 B | 2.42 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 82.74 ms | 961.66 µs | 82.16 ms | 83.73 ms | 39.7 MB | 799 B | 2.51 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 114.10 ms | 2.01 ms | 111.42 ms | 115.79 ms | 213.6 MB | 878 B | 18.76 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 14.24 ms | 881.17 µs | 13.37 ms | 17.09 ms | 129.8 MB | 878 B | 19.50 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 13.54 ms | 94.07 µs | 13.36 ms | 17.31 ms | 224.1 MB | 878 B | 19.78 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 162.45 ms | 1.30 ms | 160.11 ms | 168.35 ms | 86.9 MB | 1.0 KB | 17.39 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 9.81 ms | 270.81 µs | 9.59 ms | 17.24 ms | 518.2 MB | 1.0 KB | 17.56 ms as a whole process | the Normal program stands in |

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
| Wax | Normal | 1086.86 ms | 16.03 ms | 1075.49 ms | 1050.11 ms | 7.2 MB | 5.8 KB | 367.79 µs cold, 500 ns warm; 2.87 ms as a whole process | 2.3 MB counted by Wax; 3.2 KB compiled |
| Luau (interpreter) | Normal | 1282.25 ms | 14.32 ms | 1267.35 ms | 1278.88 ms | 22.8 MB | 5.0 KB | 5.50 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 1477.30 ms | 25.44 ms | 1445.61 ms | 1440.55 ms | 13.2 MB | 5.0 KB | 2.58 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 564.08 ms | 8.28 ms | 552.93 ms | 554.24 ms | 19.2 MB | 5.0 KB | 2.42 ms as a whole process |  |

Wax takes 85% of Luau's interpreter's time here, for reference: D184 sets no goal.

## 1,000 patrolling scripts

Tests: loading, pausing, footprint. Each script is loaded from its own copy of the same text and paused in its patrol; then every one is resumed 100 times, and then a procedure of each is called 100 times. Purpose isolates pausing: one script, resumed 1000000 times. Each row is 10 whole processes. Loading is timed three ways: every script from a text of its own, so that nothing compiled is reused; every script from the same text, where Wax reuses what it compiled, and the other engines compile once and make each script from that; and every script from a compiled file of its own, a `.waxc` for Wax and `string.dump`'s bytecode, as `luajit -b` writes it, for LuaJIT (D171). Wax frees each script loaded from a text or a file of its own inside its timing, before loading the next.

| Engine | Kind | Load, each from its own text | Load, each from the same text | Load, each from a compiled file (D141) | Resume, each | Call, each | Memory, each script | Peak memory | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 61.57 µs (±9.50 µs, least 51.21 µs) | 18.82 µs (±3.93 µs, least 13.46 µs) | 11.55 µs (±10.21 µs, least 7.21 µs) | 19 ns (±0 ns, least 18 ns) | 38 ns (±0 ns, least 37 ns) | 512 B | 4.3 MB | counted by Wax |
| Luau (interpreter) | Purpose | 10.83 µs (±808 ns, least 9.29 µs) | 17.60 µs (±874 ns, least 15.96 µs) | ? | 41 ns (±1 ns, least 39 ns) | 21 ns (±2 ns, least 19 ns) | 3.0 KB | 4.9 MB | the engine's own heap |
| LuaJIT `-joff` | Purpose | 3.90 µs (±876 ns, least 3.00 µs) | 6.70 µs (±949 ns, least 6.00 µs) | 2.00 µs (±816 ns, least 1.00 µs) | 22 ns (±1 ns, least 21 ns) | 14 ns (±1 ns, least 13 ns) | 1.2 KB | 1.9 MB | the engine's own heap |
| LuaJIT (JIT) | Purpose | 3.40 µs (±516 ns, least 3.00 µs) | 7.00 µs (±1.56 µs, least 5.00 µs) | 1.10 µs (±568 ns, least 0 ns) | 13 ns (±0 ns, least 13 ns) | 0 ns (±0 ns, least 0 ns) | 1.2 KB | 2.2 MB | the engine's own heap |
| Node `--jitless` | Purpose | 33.14 µs (±6.67 µs, least 21.00 µs) | 41.57 µs (±3.67 µs, least 37.12 µs) | ? | 57 ns (±1 ns, least 55 ns) | 30 ns (±1 ns, least 29 ns) | 0 B | 45.9 MB | the engine's own heap |
| Node (JIT) | Purpose | 30.32 µs (±7.93 µs, least 18.96 µs) | 40.00 µs (±3.60 µs, least 36.54 µs) | ? | 9 ns (±0 ns, least 8 ns) | 2 ns (±0 ns, least 2 ns) | 0 B | 53.2 MB | the engine's own heap |
| Wax | Normal | 4.58 µs (±61 ns, least 4.51 µs) | 170 ns (±15 ns, least 149 ns) | 541 ns (±10 ns, least 532 ns) | 20 ns (±0 ns, least 20 ns) | 38 ns (±1 ns, least 37 ns) | 512 B | 10.3 MB | counted by Wax |
| Luau (interpreter) | Normal | 4.92 µs (±193 ns, least 4.68 µs) | 186 ns (±10 ns, least 174 ns) | ? | 35 ns (±2 ns, least 32 ns) | 18 ns (±0 ns, least 18 ns) | 2.0 KB | 6.3 MB | the engine's own heap |
| LuaJIT `-joff` | Normal | 1.81 µs (±20 ns, least 1.78 µs) | 181 ns (±9 ns, least 172 ns) | 290 ns (±10 ns, least 273 ns) | 27 ns (±1 ns, least 26 ns) | 16 ns (±3 ns, least 13 ns) | 1.0 KB | 5.2 MB | the engine's own heap |
| LuaJIT (JIT) | Normal | 1.83 µs (±11 ns, least 1.82 µs) | 364 ns (±38 ns, least 324 ns) | 458 ns (±111 ns, least 244 ns) | 96 ns (±6 ns, least 90 ns) | 110 ns (±15 ns, least 99 ns) | 1.0 KB | 6.1 MB | the engine's own heap |
| Node `--jitless` | Normal | 1.15 µs (±24 ns, least 1.11 µs) | 674 ns (±31 ns, least 635 ns) | ? | 51 ns (±3 ns, least 49 ns) | 25 ns (±5 ns, least 23 ns) | 643 B | 48.7 MB | the engine's own heap |
| Node (JIT) | Normal | 1.10 µs (±28 ns, least 1.04 µs) | 686 ns (±26 ns, least 648 ns) | ? | 22 ns (±1 ns, least 21 ns) | 6 ns (±1 ns, least 5 ns) | 643 B | 56.1 MB | the engine's own heap |
| Wax | Ceil.source | 4.54 µs (±42 ns, least 4.47 µs) | 152 ns (±7 ns, least 143 ns) | 539 ns (±11 ns, least 523 ns) | 20 ns (±0 ns, least 20 ns) | 38 ns (±1 ns, least 37 ns) | 512 B | 10.3 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.machine | 4.61 µs (±58 ns, least 4.55 µs) | 160 ns (±8 ns, least 148 ns) | 548 ns (±19 ns, least 534 ns) | 20 ns (±0 ns, least 20 ns) | 37 ns (±0 ns, least 37 ns) | 512 B | 10.4 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.program | 3.96 µs (±81 ns, least 3.83 µs) | 134 ns (±7 ns, least 124 ns) | 467 ns (±15 ns, least 452 ns) | 17 ns (±0 ns, least 17 ns) | 34 ns (±0 ns, least 34 ns) | 512 B | 10.1 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.machine.program | 4.14 µs (±226 ns, least 4.04 µs) | 150 ns (±13 ns, least 129 ns) | 480 ns (±7 ns, least 469 ns) | 18 ns (±0 ns, least 17 ns) | 34 ns (±1 ns, least 33 ns) | 512 B | 10.2 MB | counted by Wax; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 5.00 µs (±261 ns, least 4.73 µs) | 189 ns (±13 ns, least 173 ns) | ? | 34 ns (±1 ns, least 33 ns) | 18 ns (±0 ns, least 17 ns) | 2.0 KB | 6.3 MB | the engine's own heap; the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 1.81 µs (±31 ns, least 1.78 µs) | 183 ns (±7 ns, least 171 ns) | 289 ns (±12 ns, least 278 ns) | 27 ns (±1 ns, least 27 ns) | 15 ns (±1 ns, least 14 ns) | 1.0 KB | 5.2 MB | the engine's own heap; the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.81 µs (±26 ns, least 1.78 µs) | 357 ns (±15 ns, least 340 ns) | 511 ns (±21 ns, least 492 ns) | 96 ns (±5 ns, least 91 ns) | 102 ns (±3 ns, least 99 ns) | 1.0 KB | 6.0 MB | the engine's own heap; the Normal program stands in |
| Node `--jitless` | Ceil.source | 1.14 µs (±26 ns, least 1.10 µs) | 675 ns (±21 ns, least 643 ns) | ? | 50 ns (±1 ns, least 48 ns) | 24 ns (±0 ns, least 23 ns) | 643 B | 48.7 MB | the engine's own heap; the Normal program stands in |
| Node (JIT) | Ceil.source | 1.11 µs (±24 ns, least 1.07 µs) | 664 ns (±12 ns, least 643 ns) | ? | 22 ns (±1 ns, least 21 ns) | 7 ns (±1 ns, least 5 ns) | 643 B | 56.0 MB | the engine's own heap; the Normal program stands in |

## What Wax's checks cost (Purpose)

D58 asks for the cost of Wax's checks to be measured, not guessed. Each row runs a Normal program on a build of the VM with one kind of check left out. Those builds exist only for this table: a script never runs without its checks (D17).

| Benchmark | With every check | Without the-float-check |
|---|---|---|
| `fib(32)`, recursive | 31.89 ms | 32.14 ms (+0.8%) |
| n-body, 100,000 steps | 51.73 ms | 48.27 ms (-6.7%) |
| spectral-norm, size 200 | 17.94 ms | 17.27 ms (-3.8%) |
| fannkuch-redux, 9 | 99.74 ms | 100.08 ms (+0.3%) |
| word count, 500,000 words | 24.58 ms | 24.84 ms (+1.1%) |
| text building, 20,000 joins | 342.15 µs | 341.98 µs (-0.0%) |
| binary-trees, depth 14 | 101.26 ms | 103.43 ms (+2.1%) |

## The big number types against Python (D155, D159), Normal

Python's built-ins are the bar: `int` for `HugeWhole`, and `decimal` for `Decimal` (set to decimal128's rules) and `HugeDecimal` (with room for every digit, so it's exact). `gmpy2`, Python's binding to GMP, is shown for reference, with no target; it has no decimal type, so it runs the `HugeWhole` programs only. The `Float` row shows what exactness costs.

| Program | Wax mean | Wax deviation | Wax least | Wax peak memory | Python mean | Python least | `gmpy2` mean |
|---|---|---|---|---|---|---|---|
| `HugeWhole`: 3000 factorial, 9,131 digits | 1.38 ms | 22.17 µs | 1.35 ms | 3.9 MB | 1.62 ms | 1.59 ms | 308.51 µs |
| `HugeWhole`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.41 ms | 24.41 µs | 1.37 ms | 3.6 MB | 1.53 ms | 1.50 ms | 1.12 ms |
| `Decimal`: 1,000,000 prices summed with tax, then split three ways | 117.24 ms | 512.98 µs | 116.26 ms | 3.1 MB | 165.07 ms | 164.03 ms | – |
| `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 72.64 ms | 538.09 µs | 72.03 ms | 3.1 MB | 83.85 ms | 83.23 ms | – |
| `HugeDecimal`: 2,000 years of exact 5% interest, 4,048 digits | 441.58 µs | 8.52 µs | 428.96 µs | 3.6 MB | 906.63 µs | 894.33 µs | – |
| `HugeDecimal`: the money sums, kept exactly | 94.64 ms | 2.09 ms | 90.11 ms | 3.1 MB | 170.70 ms | 164.52 ms | – |
| the money sums in `Float`s, as a yardstick | 10.21 ms | 154.67 µs | 10.03 ms | 3.0 MB | – | – | – |

## Door calls through C (D136, D152), Purpose

A loop calling a host door 1,000,000 times, each call handing it two whole numbers it multiplies and adds to a total; the time is the best of seven runs, divided by the calls. Wax's door is written in C, through Wax's C API (`crates/wax-c/tests/api_test.c`), and in Rust, which the C API aims to match. `LuaJIT`'s is a C function registered with its C API, reading its numbers with `luaL_checkinteger`, as Wax's door checks their kinds (`bench/drivers/doors.luajit.c`). Luau's C library isn't installed here, so it has no row.

| Engine | Door written in | Each call | Notes |
|---|---|---|---|
| Wax | C | 11 ns | |
| Wax | Rust | 8 ns | |
| LuaJIT `-joff` | C | 7 ns | |
| LuaJIT (JIT) | C | 7 ns | |
