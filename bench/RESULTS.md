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
- **How busy the machine was** (load averages over 1, 5 and 15 minutes): `{ 2.34 2.41 2.31 }` before, `{ 1.87 2.15 2.21 }` after. Other sessions were working on this machine during the run.
- **Runs:** each row is one process; `run` is called once (the first run), twice more to warm up, then 10 times, timed. The warmed-up Node and Java rows warm up 30 times instead; the from-cold Node row not at all.
- **Peak memory** is the whole process's, as the system reports it. **Load** is how long loading the script takes: inside the process for Wax (cold, then warm, when Wax reuses what it compiled for the same text), and as a whole process that starts, loads and stops for every engine.
- **Kinds:** Purpose isolates one thing; Normal is written plainly; Ceil is tuned. `Ceil.source` runs the tuned program on the usual build. `Ceil.machine` builds Wax's VM for this exact CPU, `Ceil.program` builds it with a profile of the benchmarks' own run, and `Ceil.machine.program` does both; a script is never compiled for a CPU (D46), so those apply to the VM. Luau, LuaJIT, Node and Java are the installed builds in every kind.

## D57's goals, judged Normal against Normal (D58)

| Goal | Benchmark | Wax | Against | Verdict |
|---|---|---|---|---|
| 1. Faster than Luau's interpreter | `fib(32)`, recursive | 31.95 ms | 73.04 ms | **met**: Wax takes 44% of its time |
| 1. Faster than Luau's interpreter | n-body, 100,000 steps | 51.57 ms | 69.55 ms | **met**: Wax takes 74% of its time |
| 1. Faster than Luau's interpreter | spectral-norm, size 200 | 17.35 ms | 26.98 ms | **met**: Wax takes 64% of its time |
| 1. Faster than Luau's interpreter | fannkuch-redux, 9 | 97.38 ms | 210.40 ms | **met**: Wax takes 46% of its time |
| 1. Faster than Luau's interpreter | word count, 500,000 words | 24.41 ms | 30.33 ms | **met**: Wax takes 80% of its time |
| 1. Faster than Luau's interpreter | text building, 20,000 joins | 350.27 µs | 161.50 ms | **met**: Wax takes 0.2% of its time |
| 1. Faster than Luau's interpreter | binary-trees, depth 14 | 101.82 ms | 132.44 ms | **met**: Wax takes 77% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.16 ms | 3.60 ms | **met**: Wax takes 60% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, resuming each | 20 ns | 34 ns | **met**: Wax takes 58% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from the same text | 158 ns | 183 ns | **met**: Wax takes 86% of its time |
| 1. Faster than Luau's interpreter | patrolling scripts, loading each from a text of its own | 4.59 µs | 4.87 µs | **met**: Wax takes 94% of its time |
| 1. Faster than LuaJIT's interpreter | `fib(32)`, recursive | 31.95 ms | 33.99 ms | **met**: Wax takes 94% of its time |
| 1. Faster than LuaJIT's interpreter | n-body, 100,000 steps | 51.57 ms | 72.46 ms | **met**: Wax takes 71% of its time |
| 1. Faster than LuaJIT's interpreter | spectral-norm, size 200 | 17.35 ms | 45.64 ms | **met**: Wax takes 38% of its time |
| 1. Faster than LuaJIT's interpreter | fannkuch-redux, 9 | 97.38 ms | 147.67 ms | **met**: Wax takes 66% of its time |
| 1. Faster than LuaJIT's interpreter | word count, 500,000 words | 24.41 ms | 31.60 ms | **met**: Wax takes 77% of its time |
| 1. Faster than LuaJIT's interpreter | text building, 20,000 joins | 350.27 µs | 42.13 ms | **met**: Wax takes 0.8% of its time |
| 1. Faster than LuaJIT's interpreter | binary-trees, depth 14 | 101.82 ms | 129.15 ms | **met**: Wax takes 79% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, the whole run: loading 1000 from one text, resuming each 100 times | 2.16 ms | 2.93 ms | **met**: Wax takes 74% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, resuming each | 20 ns | 27 ns | **met**: Wax takes 73% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from the same text | 158 ns | 186 ns | **met**: Wax takes 85% of its time |
| 1. Faster than LuaJIT's interpreter | patrolling scripts, loading each from a text of its own | 4.59 µs | 1.81 µs | for reference, no target (D150) |
| D171, D176. Within twice LuaJIT loading its own bytecode | patrolling scripts, loading each from a compiled file of its own | 544 ns | 291 ns | **met**: Wax takes 187% of its time |
| D176. Loading the same compiled file again | patrolling scripts, each loaded from one `.waxc` file, reusing what was verified | 137 ns | | for reference, no target |
| D171. Checking a `.waxc` file's signature, once per file | patrolling scripts, loading each signed file of its own, signature checked | 40.00 µs | | for reference, no target |
| D152. A door call through C as fast as a Rust door | 1,000,000 door calls from a loop | 13 ns | a Rust door: 8 ns; LuaJIT's C API: 7 ns | an aim, no target: 1.6× a Rust door's time |
| D155. Faster than Python's built-ins | `HugeWhole`: 3000 factorial, 9,131 digits | 1.36 ms | 1.58 ms | **met**: Wax takes 86% of its time |
| D155. Faster than Python's built-ins | `HugeWhole`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.40 ms | 1.53 ms | **met**: Wax takes 92% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 prices summed with tax, then split three ways | 115.18 ms | 165.54 ms | **met**: Wax takes 70% of its time |
| D155. Faster than Python's built-ins | `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 73.53 ms | 85.26 ms | **met**: Wax takes 86% of its time |
| D155. Faster than Python's built-ins | `HugeDecimal`: 2,000 years of exact 5% interest, 4,048 digits | 440.16 µs | 898.71 µs | **met**: Wax takes 49% of its time |
| D155. Faster than Python's built-ins | `HugeDecimal`: the money sums, kept exactly | 94.72 ms | 164.34 ms | **met**: Wax takes 58% of its time |
| 2. Faster than V8 `--jitless` | `fib(32)`, recursive | 31.95 ms | 96.68 ms | **met**: Wax takes 33% of its time |
| 2. Faster than V8 `--jitless` | n-body, 100,000 steps | 51.57 ms | 188.33 ms | **met**: Wax takes 27% of its time |
| 2. Within twice V8 `--jitless` | word count, 500,000 words | 24.41 ms | 51.95 ms | **met**: Wax takes 47% of its time |
| 2. Within twice V8 `--jitless` | text building, 20,000 joins | 350.27 µs | 511.05 µs | **met**: Wax takes 69% of its time |
| 6. Pausing costs about as much as a call | patrolling scripts | resume 20 ns | host call 38 ns | **met** |
| 5. Thousands of scripts, each costing kilobytes | patrolling scripts | 512 B each, counted | | **met** |

Goal 3, full V8 with its JITs, has no target, nor has LuaJIT with its JIT (D142): their rows are in every table for reference. Loading a script from a text of its own is judged against Luau's interpreter alone, with LuaJIT's shown beside it (D150). Goal 7 holds for every number here: every check was on, except in the table that measures what the checks cost.

## Java's interpreter, for reference, Normal against Normal

HotSpot's bytecode interpreter alone (`java -Xint`), each program compiled by `javac` before it runs, with Luau's interpreter beside it. No goal is set against Java; these are measured only.

| Benchmark | Wax | Java `-Xint` | Luau (interpreter) | Wax's share of Java's time |
|---|---|---|---|---|
| `fib(32)`, recursive | 31.95 ms | 91.50 ms | 73.04 ms | 35% |
| n-body, 100,000 steps | 51.57 ms | 71.49 ms | 69.55 ms | 72% |
| spectral-norm, size 200 | 17.35 ms | 27.70 ms | 26.98 ms | 63% |
| fannkuch-redux, 9 | 97.38 ms | 129.14 ms | 210.40 ms | 75% |
| word count, 500,000 words | 24.41 ms | 807.83 ms | 30.33 ms | 3.0% |
| text building, 20,000 joins | 350.27 µs | 114.70 ms | 161.50 ms | 0.3% |
| binary-trees, depth 14 | 101.82 ms | 163.00 ms | 132.44 ms | 62% |

## The pandemic simulator's speed job of 2026-11-29: before and after

Means of processes, from the full runs at 38b6848 (before) and 21bfbee (after), Wax against Luau's interpreter in
the same run. The pandemic simulator (D184) has no goal; the six rows are the last speed job's, kept no slower.

| Row | Kind | Before | After | Luau's interpreter, after |
|---|---|---|---|---|
| The pandemic simulator | Normal | 1,580.08 ms (124% of Luau's) | 1,183.79 ms (92%) | 1,281.16 ms |
| word count | Purpose | 60.18 ms | 61.11 ms | see its table |
| spectral-norm | Purpose | 13.87 ms | 13.81 ms | see its table |
| fannkuch-redux | Purpose | 82.99 ms | 80.88 ms | see its table |
| n-body | Normal | 53.97 ms | 51.57 ms | see its table |
| loading each from a text of its own | Purpose | 70.47 µs | 64.97 µs | see its table |
| a host's call | Normal | 38 ns | 38 ns | see its table |

What changed: comparing a value with a case that carries nothing is one instruction, and no comparison asks the
system for memory (1,580 to about 1,280 ms by hand); small records, cases and lists reuse the room of ones freed
before, charged exactly as new room is (to about 1,180). Word count's 1.5% is within what alternating runs of the
two builds showed (58.4 to 59.5 ms against 58.0 to 59.4). Letting names that are done let go of their values early,
so a record set through another name isn't copied, would take it to about 1,070 ms; it's built but off, since it
would count fewer steps and less memory, and is a proposal to the design session (PROGRESS.md, C39).

## `fib(32)`, recursive

Tests: calls. Purpose isolates calls alone: a procedure calling itself 1,000 deep, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 87.00 ms | 367.52 µs | 86.35 ms | 105.93 ms | 3.0 MB | 377 B | 831.12 µs cold, 500 ns warm; 2.70 ms as a whole process | 32.0 KB counted by Wax; 176 B compiled |
| Luau (interpreter) | Purpose | 197.67 ms | 471.47 µs | 197.17 ms | 197.65 ms | 4.8 MB | 339 B | 5.33 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 90.93 ms | 1.04 ms | 89.54 ms | 89.47 ms | 1.9 MB | 339 B | 2.70 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 44.23 ms | 257.46 µs | 43.71 ms | 48.24 ms | 2.3 MB | 339 B | 2.66 ms as a whole process |  |
| Node `--jitless` | Purpose | 332.46 ms | 4.27 ms | 328.51 ms | 330.75 ms | 43.5 MB | 362 B | 20.44 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 128.50 ms | 5.53 ms | 124.44 ms | 125.73 ms | 49.2 MB | 362 B | 18.91 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 125.89 ms | 1.64 ms | 124.13 ms | 126.43 ms | 49.4 MB | 362 B | 19.75 ms as a whole process |  |
| Java `-Xint` | Purpose | 209.41 ms | 2.70 ms | 204.39 ms | 210.03 ms | 38.5 MB | 373 B | 16.88 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 43.53 ms | 323.30 µs | 42.98 ms | 45.43 ms | 42.0 MB | 373 B | 17.67 ms as a whole process |  |
| Wax | Normal | 31.95 ms | 563.81 µs | 31.17 ms | 32.40 ms | 3.0 MB | 169 B | 87.17 µs cold, 291 ns warm; 2.48 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled |
| Luau (interpreter) | Normal | 73.04 ms | 636.53 µs | 71.63 ms | 71.78 ms | 4.8 MB | 143 B | 5.04 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 33.99 ms | 224.76 µs | 33.67 ms | 34.07 ms | 1.9 MB | 143 B | 2.61 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 7.36 ms | 44.88 µs | 7.32 ms | 7.66 ms | 2.2 MB | 143 B | 2.53 ms as a whole process |  |
| Node `--jitless` | Normal | 96.68 ms | 525.82 µs | 96.07 ms | 96.99 ms | 43.6 MB | 137 B | 19.79 ms as a whole process |  |
| Node (JIT), from cold | Normal | 9.55 ms | 135.03 µs | 9.48 ms | 9.82 ms | 48.7 MB | 137 B | 19.57 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 9.59 ms | 32.76 µs | 9.54 ms | 10.86 ms | 48.7 MB | 137 B | 19.79 ms as a whole process |  |
| Java `-Xint` | Normal | 91.50 ms | 1.98 ms | 89.58 ms | 91.05 ms | 38.5 MB | 153 B | 17.19 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 2.93 ms | 53.26 µs | 2.90 ms | 3.33 ms | 41.9 MB | 153 B | 18.40 ms as a whole process |  |
| Wax | Ceil.source | 31.47 ms | 454.39 µs | 30.84 ms | 32.99 ms | 3.0 MB | 169 B | 86.54 µs cold, 333 ns warm; 2.78 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 30.43 ms | 295.95 µs | 30.14 ms | 49.34 ms | 2.9 MB | 169 B | 1.11 ms cold, 666 ns warm; 2.58 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.program | 29.52 ms | 212.78 µs | 29.19 ms | 50.69 ms | 2.6 MB | 169 B | 846.71 µs cold, 667 ns warm; 2.62 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 32.92 ms | 425.63 µs | 32.26 ms | 54.20 ms | 2.6 MB | 169 B | 923.92 µs cold, 500 ns warm; 2.67 ms as a whole process | 2.0 KB counted by Wax; 88 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 70.29 ms | 167.99 µs | 70.02 ms | 70.48 ms | 4.8 MB | 143 B | 5.13 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 33.93 ms | 56.30 µs | 33.86 ms | 33.74 ms | 1.9 MB | 143 B | 2.41 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 7.06 ms | 23.49 µs | 7.03 ms | 7.38 ms | 2.2 MB | 143 B | 2.42 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 95.51 ms | 437.33 µs | 94.86 ms | 94.43 ms | 43.6 MB | 137 B | 19.18 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 9.96 ms | 686.55 µs | 9.37 ms | 9.62 ms | 48.8 MB | 137 B | 18.74 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 9.82 ms | 268.85 µs | 9.50 ms | 9.87 ms | 48.9 MB | 137 B | 19.17 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 92.60 ms | 673.00 µs | 90.98 ms | 91.28 ms | 38.6 MB | 153 B | 17.08 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 2.94 ms | 53.68 µs | 2.90 ms | 3.26 ms | 42.0 MB | 153 B | 17.60 ms as a whole process | the Normal program stands in |

## n-body, 100,000 steps

Tests: float maths, records. Purpose isolates float maths on one record's fields, 5,000,000 times, with nothing called or allocated.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 48.58 ms | 452.04 µs | 47.90 ms | 49.12 ms | 3.0 MB | 532 B | 139.62 µs cold, 292 ns warm; 2.64 ms as a whole process | 512 B counted by Wax; 232 B compiled |
| Luau (interpreter) | Purpose | 92.66 ms | 428.00 µs | 91.83 ms | 92.43 ms | 4.9 MB | 433 B | 5.31 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 77.33 ms | 520.02 µs | 76.63 ms | 76.33 ms | 1.9 MB | 433 B | 2.52 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 6.75 ms | 20.37 µs | 6.72 ms | 6.81 ms | 2.1 MB | 433 B | 2.48 ms as a whole process |  |
| Node `--jitless` | Purpose | 242.57 ms | 1.95 ms | 240.80 ms | 244.48 ms | 46.6 MB | 460 B | 19.63 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 19.02 ms | 192.52 µs | 18.78 ms | 18.61 ms | 50.4 MB | 460 B | 19.14 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 18.89 ms | 192.87 µs | 18.52 ms | 18.75 ms | 50.4 MB | 460 B | 18.84 ms as a whole process |  |
| Java `-Xint` | Purpose | 97.60 ms | 1.22 ms | 96.49 ms | 96.47 ms | 38.4 MB | 522 B | 17.24 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 6.12 ms | 115.11 µs | 5.91 ms | 17.47 ms | 42.0 MB | 522 B | 17.59 ms as a whole process |  |
| Wax | Normal | 51.57 ms | 190.48 µs | 51.31 ms | 53.61 ms | 3.5 MB | 3.4 KB | 312.17 µs cold, 375 ns warm; 2.88 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Luau (interpreter) | Normal | 69.55 ms | 192.82 µs | 69.28 ms | 69.68 ms | 4.8 MB | 3.0 KB | 5.31 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 72.46 ms | 378.14 µs | 71.77 ms | 71.74 ms | 1.9 MB | 3.0 KB | 2.48 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 5.26 ms | 26.58 µs | 5.22 ms | 5.46 ms | 2.2 MB | 3.0 KB | 2.53 ms as a whole process |  |
| Node `--jitless` | Normal | 188.33 ms | 3.06 ms | 184.38 ms | 198.13 ms | 48.2 MB | 3.1 KB | 20.02 ms as a whole process |  |
| Node (JIT), from cold | Normal | 3.93 ms | 23.09 µs | 3.88 ms | 5.79 ms | 52.0 MB | 3.1 KB | 20.06 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 3.89 ms | 29.93 µs | 3.86 ms | 5.90 ms | 52.1 MB | 3.1 KB | 20.59 ms as a whole process |  |
| Java `-Xint` | Normal | 71.49 ms | 11.39 ms | 66.77 ms | 66.11 ms | 38.5 MB | 3.4 KB | 17.59 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 3.50 ms | 52.75 µs | 3.45 ms | 7.83 ms | 43.7 MB | 3.4 KB | 19.09 ms as a whole process |  |
| Wax | Ceil.source | 48.30 ms | 889.00 µs | 47.36 ms | 48.75 ms | 3.5 MB | 3.4 KB | 280.54 µs cold, 334 ns warm; 2.99 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.machine | 49.22 ms | 821.53 µs | 48.20 ms | 50.19 ms | 3.4 MB | 3.4 KB | 321.42 µs cold, 291 ns warm; 2.99 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.program | 41.14 ms | 258.23 µs | 40.70 ms | 40.76 ms | 3.1 MB | 3.4 KB | 281.58 µs cold, 250 ns warm; 2.99 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Wax | Ceil.machine.program | 40.02 ms | 175.93 µs | 39.68 ms | 40.38 ms | 3.1 MB | 3.4 KB | 284.12 µs cold, 292 ns warm; 2.83 ms as a whole process | 2.0 KB counted by Wax; 1.8 KB compiled |
| Luau (interpreter) | Ceil.source | 70.11 ms | 380.18 µs | 69.59 ms | 70.42 ms | 4.8 MB | 3.0 KB | 5.63 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 72.61 ms | 389.00 µs | 71.96 ms | 73.61 ms | 1.9 MB | 3.0 KB | 2.55 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 5.58 ms | 698.16 µs | 5.19 ms | 5.52 ms | 2.2 MB | 3.0 KB | 2.99 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 179.35 ms | 4.42 ms | 173.76 ms | 193.13 ms | 48.3 MB | 3.1 KB | 19.06 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 3.92 ms | 70.04 µs | 3.84 ms | 5.76 ms | 52.0 MB | 3.1 KB | 20.05 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 3.89 ms | 26.68 µs | 3.86 ms | 5.76 ms | 52.0 MB | 3.1 KB | 19.18 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 61.49 ms | 536.09 µs | 60.75 ms | 61.84 ms | 38.4 MB | 3.4 KB | 19.01 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 3.53 ms | 59.03 µs | 3.49 ms | 7.95 ms | 43.6 MB | 3.4 KB | 17.80 ms as a whole process | the Normal program stands in |

## spectral-norm, size 200

Tests: loops, arrays, floats. Purpose isolates a loop over a list of 1,000 floats, 20,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 13.81 ms | 97.02 µs | 13.67 ms | 13.87 ms | 3.1 MB | 393 B | 99.58 µs cold, 291 ns warm; 2.68 ms as a whole process | 8.5 KB counted by Wax; 216 B compiled |
| Luau (interpreter) | Purpose | 46.02 ms | 422.50 µs | 45.66 ms | 45.24 ms | 4.9 MB | 366 B | 5.34 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 77.89 ms | 446.87 µs | 77.47 ms | 77.68 ms | 2.0 MB | 366 B | 2.54 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 22.85 ms | 208.47 µs | 22.62 ms | 23.12 ms | 2.2 MB | 366 B | 2.40 ms as a whole process |  |
| Node `--jitless` | Purpose | 380.26 ms | 4.70 ms | 375.41 ms | 383.55 ms | 48.7 MB | 398 B | 19.50 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 34.88 ms | 36.87 ms | 15.41 ms | 19.54 ms | 52.9 MB | 398 B | 20.12 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 15.32 ms | 418.41 µs | 14.50 ms | 20.99 ms | 55.3 MB | 398 B | 19.73 ms as a whole process |  |
| Java `-Xint` | Purpose | 76.28 ms | 876.28 µs | 75.41 ms | 79.18 ms | 38.6 MB | 426 B | 17.23 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 9.69 ms | 178.35 µs | 9.47 ms | 12.33 ms | 42.4 MB | 426 B | 17.53 ms as a whole process |  |
| Wax | Normal | 17.35 ms | 146.87 µs | 17.16 ms | 17.35 ms | 3.2 MB | 1.2 KB | 151.12 µs cold, 334 ns warm; 2.64 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled |
| Luau (interpreter) | Normal | 26.98 ms | 392.38 µs | 26.39 ms | 27.43 ms | 4.8 MB | 981 B | 5.21 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 45.64 ms | 937.07 µs | 43.84 ms | 43.43 ms | 2.0 MB | 981 B | 2.56 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 1.53 ms | 29.51 µs | 1.51 ms | 1.71 ms | 2.3 MB | 981 B | 2.56 ms as a whole process |  |
| Node `--jitless` | Normal | 63.61 ms | 626.70 µs | 62.82 ms | 63.92 ms | 48.7 MB | 1.0 KB | 18.89 ms as a whole process |  |
| Node (JIT), from cold | Normal | 1.60 ms | 224.60 µs | 1.43 ms | 3.30 ms | 53.0 MB | 1.0 KB | 19.52 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 1.68 ms | 27.89 µs | 1.64 ms | 3.55 ms | 52.9 MB | 1.0 KB | 19.14 ms as a whole process |  |
| Java `-Xint` | Normal | 27.70 ms | 316.54 µs | 27.17 ms | 27.54 ms | 39.3 MB | 1.1 KB | 17.09 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 679.28 µs | 51.71 µs | 654.62 µs | 4.42 ms | 44.7 MB | 1.1 KB | 17.64 ms as a whole process |  |
| Wax | Ceil.source | 18.49 ms | 136.78 µs | 18.30 ms | 18.35 ms | 3.3 MB | 1.2 KB | 155.00 µs cold, 250 ns warm; 2.65 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 18.11 ms | 106.08 µs | 17.96 ms | 18.79 ms | 3.2 MB | 1.2 KB | 164.96 µs cold, 250 ns warm; 2.77 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.program | 17.70 ms | 109.66 µs | 17.59 ms | 17.78 ms | 2.9 MB | 1.2 KB | 145.50 µs cold, 166 ns warm; 2.84 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 18.49 ms | 321.57 µs | 18.08 ms | 18.30 ms | 3.0 MB | 1.2 KB | 133.79 µs cold, 334 ns warm; 2.82 ms as a whole process | 9.2 KB counted by Wax; 992 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 30.15 ms | 733.65 µs | 29.27 ms | 29.85 ms | 4.8 MB | 981 B | 5.22 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 51.40 ms | 8.24 ms | 46.35 ms | 45.69 ms | 2.0 MB | 981 B | 2.50 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.57 ms | 37.40 µs | 1.53 ms | 1.74 ms | 2.3 MB | 981 B | 2.42 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 63.21 ms | 428.21 µs | 62.83 ms | 63.88 ms | 48.6 MB | 1.0 KB | 19.24 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 1.63 ms | 168.80 µs | 1.48 ms | 3.34 ms | 52.9 MB | 1.0 KB | 19.40 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 1.69 ms | 40.19 µs | 1.63 ms | 3.51 ms | 53.0 MB | 1.0 KB | 20.95 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 27.56 ms | 415.68 µs | 27.07 ms | 27.62 ms | 39.4 MB | 1.1 KB | 18.98 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 699.10 µs | 61.35 µs | 662.08 µs | 5.09 ms | 44.7 MB | 1.1 KB | 17.93 ms as a whole process | the Normal program stands in |

## fannkuch-redux, 9

Tests: array shuffling, `Whole` maths. Purpose isolates reversing a list of 16 whole numbers in place, 1,000,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 80.88 ms | 1.74 ms | 78.23 ms | 83.32 ms | 3.0 MB | 596 B | 126.50 µs cold, 292 ns warm; 2.64 ms as a whole process | 688 B counted by Wax; 280 B compiled |
| Luau (interpreter) | Purpose | 88.94 ms | 1.09 ms | 87.17 ms | 89.15 ms | 4.8 MB | 523 B | 5.48 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 53.16 ms | 507.51 µs | 52.45 ms | 51.97 ms | 1.9 MB | 523 B | 2.61 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 6.23 ms | 24.92 µs | 6.20 ms | 6.37 ms | 2.2 MB | 523 B | 2.52 ms as a whole process |  |
| Node `--jitless` | Purpose | 147.07 ms | 596.43 µs | 145.84 ms | 149.74 ms | 43.5 MB | 568 B | 19.24 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 3.69 ms | 31.78 µs | 3.65 ms | 4.45 ms | 49.4 MB | 568 B | 19.84 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 3.69 ms | 32.51 µs | 3.63 ms | 4.63 ms | 49.5 MB | 568 B | 19.02 ms as a whole process |  |
| Java `-Xint` | Purpose | 86.37 ms | 672.31 µs | 85.19 ms | 84.48 ms | 38.5 MB | 578 B | 17.13 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 3.52 ms | 26.53 µs | 3.47 ms | 5.81 ms | 42.1 MB | 578 B | 17.61 ms as a whole process |  |
| Wax | Normal | 97.38 ms | 1.16 ms | 96.16 ms | 102.44 ms | 3.2 MB | 1.8 KB | 161.54 µs cold, 375 ns warm; 2.75 ms as a whole process | 984 B counted by Wax; 664 B compiled |
| Luau (interpreter) | Normal | 210.40 ms | 1.84 ms | 205.21 ms | 212.66 ms | 4.8 MB | 1.7 KB | 5.14 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 147.67 ms | 444.66 µs | 147.10 ms | 145.50 ms | 2.0 MB | 1.7 KB | 2.51 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 49.06 ms | 351.15 µs | 48.54 ms | 49.58 ms | 2.3 MB | 1.7 KB | 2.48 ms as a whole process |  |
| Node `--jitless` | Normal | 156.18 ms | 720.74 µs | 155.26 ms | 156.97 ms | 45.6 MB | 1.7 KB | 19.00 ms as a whole process |  |
| Node (JIT), from cold | Normal | 14.16 ms | 74.52 µs | 14.07 ms | 15.70 ms | 52.2 MB | 1.7 KB | 19.82 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 14.56 ms | 105.45 µs | 14.36 ms | 15.94 ms | 52.3 MB | 1.7 KB | 19.31 ms as a whole process |  |
| Java `-Xint` | Normal | 129.14 ms | 936.47 µs | 127.23 ms | 130.14 ms | 51.2 MB | 1.7 KB | 16.99 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 12.78 ms | 262.67 µs | 12.42 ms | 18.14 ms | 75.1 MB | 1.7 KB | 17.86 ms as a whole process |  |
| Wax | Ceil.source | 99.82 ms | 450.18 µs | 98.68 ms | 99.89 ms | 3.2 MB | 1.8 KB | 162.62 µs cold, 292 ns warm; 2.78 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 102.59 ms | 1.11 ms | 101.71 ms | 110.11 ms | 3.2 MB | 1.8 KB | 155.79 µs cold, 250 ns warm; 2.84 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.program | 99.08 ms | 201.87 µs | 98.77 ms | 99.77 ms | 2.9 MB | 1.8 KB | 137.42 µs cold, 208 ns warm; 2.55 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 98.92 ms | 435.53 µs | 98.40 ms | 98.68 ms | 3.0 MB | 1.8 KB | 155.08 µs cold, 209 ns warm; 2.97 ms as a whole process | 984 B counted by Wax; 664 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 210.54 ms | 2.53 ms | 203.50 ms | 212.60 ms | 4.8 MB | 1.7 KB | 5.30 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 147.85 ms | 224.93 µs | 147.52 ms | 145.39 ms | 2.0 MB | 1.7 KB | 2.62 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 49.32 ms | 392.69 µs | 48.40 ms | 49.47 ms | 2.3 MB | 1.7 KB | 2.57 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 156.43 ms | 765.07 µs | 155.17 ms | 157.26 ms | 45.6 MB | 1.7 KB | 19.10 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 14.99 ms | 68.87 µs | 14.85 ms | 16.44 ms | 52.3 MB | 1.7 KB | 19.37 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 14.72 ms | 115.05 µs | 14.52 ms | 16.11 ms | 52.2 MB | 1.7 KB | 18.96 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 125.93 ms | 1.36 ms | 124.46 ms | 129.41 ms | 51.2 MB | 1.7 KB | 17.05 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 12.80 ms | 223.11 µs | 12.50 ms | 19.36 ms | 82.1 MB | 1.7 KB | 17.90 ms as a whole process | the Normal program stands in |

## word count, 500,000 words

Tests: `Dict` and `Text`. Purpose isolates looking up and counting 1,000 text keys in a `Dict`, 5,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 61.11 ms | 978.47 µs | 59.64 ms | 61.02 ms | 3.6 MB | 533 B | 112.08 µs cold, 458 ns warm; 2.76 ms as a whole process | 162.0 KB counted by Wax; 328 B compiled |
| Luau (interpreter) | Purpose | 63.35 ms | 823.67 µs | 62.51 ms | 63.04 ms | 4.8 MB | 540 B | 5.63 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 30.38 ms | 199.73 µs | 30.10 ms | 28.52 ms | 2.2 MB | 540 B | 2.40 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 4.80 ms | 65.19 µs | 4.71 ms | 4.91 ms | 2.4 MB | 540 B | 2.62 ms as a whole process |  |
| Node `--jitless` | Purpose | 245.37 ms | 2.40 ms | 240.79 ms | 249.92 ms | 48.8 MB | 514 B | 18.72 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 87.70 ms | 25.03 ms | 64.38 ms | 90.26 ms | 52.7 MB | 514 B | 19.31 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 65.65 ms | 756.28 µs | 64.81 ms | 91.12 ms | 52.9 MB | 514 B | 19.68 ms as a whole process |  |
| Java `-Xint` | Purpose | 1932.12 ms | 17.02 ms | 1913.62 ms | 1956.72 ms | 53.8 MB | 588 B | 17.24 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 35.69 ms | 545.16 µs | 34.83 ms | 63.19 ms | 156.8 MB | 588 B | 17.50 ms as a whole process |  |
| Wax | Normal | 24.41 ms | 60.99 µs | 24.29 ms | 24.35 ms | 4.3 MB | 538 B | 115.79 µs cold, 375 ns warm; 2.54 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled |
| Luau (interpreter) | Normal | 30.33 ms | 359.28 µs | 29.53 ms | 29.96 ms | 6.0 MB | 478 B | 5.26 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 31.60 ms | 662.18 µs | 29.85 ms | 31.03 ms | 3.0 MB | 478 B | 2.53 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 12.48 ms | 543.81 µs | 11.93 ms | 13.25 ms | 3.4 MB | 478 B | 2.45 ms as a whole process |  |
| Node `--jitless` | Normal | 51.95 ms | 303.90 µs | 51.54 ms | 53.09 ms | 56.6 MB | 477 B | 19.01 ms as a whole process |  |
| Node (JIT), from cold | Normal | 35.58 ms | 261.09 µs | 35.27 ms | 36.14 ms | 62.5 MB | 477 B | 19.83 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 37.07 ms | 487.51 µs | 36.51 ms | 36.41 ms | 87.8 MB | 477 B | 20.76 ms as a whole process |  |
| Java `-Xint` | Normal | 807.83 ms | 11.37 ms | 796.19 ms | 831.49 ms | 51.6 MB | 527 B | 16.76 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 14.82 ms | 173.80 µs | 14.59 ms | 32.14 ms | 159.2 MB | 527 B | 17.56 ms as a whole process |  |
| Wax | Ceil.source | 24.39 ms | 139.43 µs | 24.15 ms | 24.36 ms | 4.3 MB | 538 B | 117.50 µs cold, 292 ns warm; 2.67 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 24.59 ms | 141.56 µs | 24.40 ms | 24.50 ms | 4.2 MB | 538 B | 121.46 µs cold, 375 ns warm; 2.71 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.program | 22.28 ms | 167.14 µs | 21.96 ms | 22.35 ms | 4.1 MB | 538 B | 98.62 µs cold, 167 ns warm; 2.47 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 22.37 ms | 69.48 µs | 22.28 ms | 21.87 ms | 4.1 MB | 538 B | 106.33 µs cold, 208 ns warm; 2.64 ms as a whole process | 625.5 KB counted by Wax; 288 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 30.37 ms | 282.11 µs | 29.86 ms | 30.15 ms | 6.0 MB | 478 B | 4.99 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 32.28 ms | 362.53 µs | 31.55 ms | 31.35 ms | 3.0 MB | 478 B | 2.49 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 12.65 ms | 426.33 µs | 11.78 ms | 13.38 ms | 3.4 MB | 478 B | 2.52 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 52.26 ms | 402.00 µs | 51.60 ms | 53.50 ms | 56.6 MB | 477 B | 18.56 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 35.48 ms | 443.66 µs | 34.69 ms | 36.17 ms | 62.6 MB | 477 B | 19.13 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 35.53 ms | 276.78 µs | 35.03 ms | 35.80 ms | 88.3 MB | 477 B | 19.47 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 808.82 ms | 2.81 ms | 805.16 ms | 812.69 ms | 54.1 MB | 527 B | 16.70 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 14.95 ms | 326.74 µs | 14.67 ms | 31.88 ms | 159.3 MB | 527 B | 17.45 ms as a whole process | the Normal program stands in |

## text building, 20,000 joins

Tests: joining text many times. Purpose isolates one text growing by two characters, 30,000 times.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 307.68 µs | 9.58 µs | 298.38 µs | 329.92 µs | 3.3 MB | 215 B | 78.96 µs cold, 459 ns warm; 2.56 ms as a whole process | 64.6 KB counted by Wax; 96 B compiled |
| Luau (interpreter) | Purpose | 144.62 ms | 432.63 µs | 143.86 ms | 146.25 ms | 10.1 MB | 195 B | 5.17 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 32.31 ms | 262.95 µs | 32.10 ms | 31.39 ms | 3.6 MB | 195 B | 2.34 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 20.60 ms | 266.91 µs | 20.39 ms | 20.91 ms | 3.8 MB | 195 B | 2.46 ms as a whole process |  |
| Node `--jitless` | Purpose | 368.18 µs | 147.05 µs | 232.17 µs | 1.05 ms | 52.6 MB | 223 B | 18.88 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 216.65 µs | 155.19 µs | 80.38 µs | 927.67 µs | 57.8 MB | 223 B | 18.95 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 173.24 µs | 160.94 µs | 62.83 µs | 936.58 µs | 58.6 MB | 223 B | 19.11 ms as a whole process |  |
| Java `-Xint` | Purpose | 102.64 ms | 622.65 µs | 101.87 ms | 121.13 ms | 399.0 MB | 234 B | 17.09 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 26.37 ms | 320.43 µs | 26.06 ms | 48.91 ms | 1 GB | 234 B | 17.57 ms as a whole process |  |
| Wax | Normal | 350.27 µs | 6.54 µs | 344.75 µs | 379.75 µs | 3.5 MB | 182 B | 98.46 µs cold, 417 ns warm; 2.66 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled |
| Luau (interpreter) | Normal | 161.50 ms | 640.42 µs | 160.66 ms | 164.40 ms | 11.5 MB | 138 B | 5.03 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 42.13 ms | 406.71 µs | 41.54 ms | 40.87 ms | 4.9 MB | 138 B | 2.52 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 20.02 ms | 296.52 µs | 19.71 ms | 21.04 ms | 5.1 MB | 138 B | 2.55 ms as a whole process |  |
| Node `--jitless` | Normal | 511.05 µs | 340.80 µs | 278.96 µs | 1.13 ms | 61.4 MB | 155 B | 19.49 ms as a whole process |  |
| Node (JIT), from cold | Normal | 505.14 µs | 493.66 µs | 125.83 µs | 1.12 ms | 65.2 MB | 155 B | 19.19 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 280.67 µs | 336.44 µs | 124.04 µs | 1.08 ms | 69.3 MB | 155 B | 19.21 ms as a whole process |  |
| Java `-Xint` | Normal | 114.70 ms | 301.03 µs | 114.07 ms | 134.74 ms | 399.2 MB | 169 B | 16.66 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 32.92 ms | 242.51 µs | 32.57 ms | 56.49 ms | 1 GB | 169 B | 17.75 ms as a whole process |  |
| Wax | Ceil.source | 351.20 µs | 12.23 µs | 336.83 µs | 370.17 µs | 3.5 MB | 182 B | 86.12 µs cold, 416 ns warm; 2.60 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 355.79 µs | 8.38 µs | 344.42 µs | 385.25 µs | 3.4 MB | 182 B | 101.96 µs cold, 333 ns warm; 2.59 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.program | 282.30 µs | 8.43 µs | 274.50 µs | 320.58 µs | 3.2 MB | 182 B | 64.54 µs cold, 208 ns warm; 2.56 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 287.63 µs | 7.63 µs | 280.08 µs | 308.17 µs | 3.2 MB | 182 B | 67.58 µs cold, 292 ns warm; 2.46 ms as a whole process | 128.6 KB counted by Wax; 80 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 161.99 ms | 1.17 ms | 160.22 ms | 163.57 ms | 12.0 MB | 138 B | 5.16 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 42.02 ms | 208.85 µs | 41.62 ms | 40.89 ms | 4.8 MB | 138 B | 2.46 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 19.41 ms | 229.42 µs | 19.10 ms | 20.14 ms | 5.2 MB | 138 B | 2.48 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 520.80 µs | 355.26 µs | 270.92 µs | 1.14 ms | 61.6 MB | 155 B | 18.53 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 500.66 µs | 481.87 µs | 125.75 µs | 1.09 ms | 65.3 MB | 155 B | 18.97 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 281.15 µs | 333.38 µs | 122.71 µs | 1.05 ms | 69.5 MB | 155 B | 19.19 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 11.13 ms | 225.64 µs | 10.88 ms | 11.37 ms | 42.5 MB | 322 B | 17.07 ms as a whole process |  |
| Java (JIT), warmed up | Ceil.source | 110.50 µs | 70.90 µs | 83.33 µs | 1.49 ms | 53.7 MB | 322 B | 18.09 ms as a whole process |  |

## binary-trees, depth 14

Tests: making and dropping heap values (joined by D72). Purpose isolates making and dropping a tree 10 deep, 2,000 times, never reading it.

| Engine | Kind | Mean | Deviation | Least | First run | Peak memory | Program | Load | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 78.25 ms | 318.32 µs | 77.71 ms | 81.00 ms | 3.2 MB | 519 B | 106.42 µs cold, 250 ns warm; 2.69 ms as a whole process | 65.9 KB counted by Wax; 216 B compiled |
| Luau (interpreter) | Purpose | 95.40 ms | 447.43 µs | 94.64 ms | 96.43 ms | 4.8 MB | 411 B | 5.18 ms as a whole process |  |
| LuaJIT `-joff` | Purpose | 118.34 ms | 1.34 ms | 116.27 ms | 118.89 ms | 2.6 MB | 411 B | 2.49 ms as a whole process |  |
| LuaJIT (JIT) | Purpose | 94.85 ms | 658.66 µs | 94.02 ms | 95.33 ms | 2.9 MB | 411 B | 2.43 ms as a whole process |  |
| Node `--jitless` | Purpose | 76.43 ms | 849.12 µs | 75.48 ms | 80.64 ms | 59.8 MB | 444 B | 19.02 ms as a whole process |  |
| Node (JIT), from cold | Purpose | 10.45 ms | 298.07 µs | 10.17 ms | 12.99 ms | 65.8 MB | 444 B | 18.40 ms as a whole process |  |
| Node (JIT), warmed up | Purpose | 10.35 ms | 605.58 µs | 10.01 ms | 12.83 ms | 114.9 MB | 444 B | 18.90 ms as a whole process |  |
| Java `-Xint` | Purpose | 148.67 ms | 911.91 µs | 147.48 ms | 151.09 ms | 70.1 MB | 595 B | 16.67 ms as a whole process |  |
| Java (JIT), warmed up | Purpose | 10.15 ms | 177.59 µs | 9.94 ms | 15.07 ms | 401.7 MB | 595 B | 17.36 ms as a whole process |  |
| Wax | Normal | 101.82 ms | 559.37 µs | 100.71 ms | 103.77 ms | 8.9 MB | 956 B | 132.58 µs cold, 292 ns warm; 2.67 ms as a whole process | 4.0 MB counted by Wax; 592 B compiled |
| Luau (interpreter) | Normal | 132.44 ms | 1.67 ms | 130.15 ms | 130.09 ms | 41.5 MB | 799 B | 5.20 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 129.15 ms | 1.05 ms | 127.54 ms | 128.90 ms | 41.6 MB | 799 B | 2.60 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 81.18 ms | 1.17 ms | 79.14 ms | 81.81 ms | 41.6 MB | 799 B | 2.38 ms as a whole process |  |
| Node `--jitless` | Normal | 113.24 ms | 2.02 ms | 111.56 ms | 117.31 ms | 213.5 MB | 878 B | 18.92 ms as a whole process |  |
| Node (JIT), from cold | Normal | 14.33 ms | 900.15 µs | 13.32 ms | 17.14 ms | 129.7 MB | 878 B | 19.76 ms as a whole process |  |
| Node (JIT), warmed up | Normal | 13.41 ms | 135.65 µs | 13.21 ms | 17.04 ms | 224.4 MB | 878 B | 19.84 ms as a whole process |  |
| Java `-Xint` | Normal | 163.00 ms | 899.98 µs | 161.84 ms | 166.36 ms | 86.8 MB | 1.0 KB | 19.39 ms as a whole process |  |
| Java (JIT), warmed up | Normal | 9.83 ms | 234.49 µs | 9.64 ms | 17.65 ms | 518.8 MB | 1.0 KB | 19.86 ms as a whole process |  |
| Wax | Ceil.source | 102.58 ms | 487.27 µs | 101.81 ms | 104.95 ms | 8.8 MB | 956 B | 166.42 µs cold, 500 ns warm; 2.75 ms as a whole process | 4.0 MB counted by Wax; 592 B compiled; the Normal program stands in |
| Wax | Ceil.machine | 100.24 ms | 1.10 ms | 98.36 ms | 100.62 ms | 8.8 MB | 956 B | 133.42 µs cold, 250 ns warm; 2.91 ms as a whole process | 4.0 MB counted by Wax; 592 B compiled; the Normal program stands in |
| Wax | Ceil.program | 96.28 ms | 721.72 µs | 95.15 ms | 98.55 ms | 8.5 MB | 956 B | 110.08 µs cold, 125 ns warm; 2.78 ms as a whole process | 4.0 MB counted by Wax; 592 B compiled; the Normal program stands in |
| Wax | Ceil.machine.program | 94.87 ms | 672.86 µs | 94.08 ms | 96.90 ms | 8.6 MB | 956 B | 115.88 µs cold, 209 ns warm; 2.66 ms as a whole process | 4.0 MB counted by Wax; 592 B compiled; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 134.90 ms | 3.37 ms | 131.98 ms | 127.44 ms | 39.5 MB | 799 B | 5.26 ms as a whole process | the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 128.14 ms | 976.59 µs | 126.95 ms | 128.01 ms | 41.6 MB | 799 B | 2.64 ms as a whole process | the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 82.39 ms | 1.07 ms | 80.20 ms | 81.28 ms | 40.0 MB | 799 B | 2.62 ms as a whole process | the Normal program stands in |
| Node `--jitless` | Ceil.source | 116.01 ms | 1.84 ms | 114.04 ms | 116.95 ms | 213.3 MB | 878 B | 18.97 ms as a whole process | the Normal program stands in |
| Node (JIT), from cold | Ceil.source | 14.28 ms | 924.66 µs | 13.21 ms | 17.20 ms | 129.7 MB | 878 B | 19.14 ms as a whole process | the Normal program stands in |
| Node (JIT), warmed up | Ceil.source | 13.49 ms | 148.30 µs | 13.28 ms | 17.22 ms | 223.9 MB | 878 B | 19.97 ms as a whole process | the Normal program stands in |
| Java `-Xint` | Ceil.source | 160.06 ms | 851.54 µs | 158.70 ms | 161.00 ms | 86.9 MB | 1.0 KB | 17.32 ms as a whole process | the Normal program stands in |
| Java (JIT), warmed up | Ceil.source | 9.73 ms | 252.67 µs | 9.53 ms | 16.90 ms | 518.2 MB | 1.0 KB | 17.81 ms as a whole process | the Normal program stands in |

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
| Wax | Normal | 1183.79 ms | 6.69 ms | 1175.10 ms | 1162.78 ms | 7.2 MB | 5.8 KB | 369.25 µs cold, 459 ns warm; 3.12 ms as a whole process | 2.3 MB counted by Wax; 3.1 KB compiled |
| Luau (interpreter) | Normal | 1281.16 ms | 15.31 ms | 1271.10 ms | 1275.20 ms | 23.2 MB | 5.0 KB | 5.35 ms as a whole process |  |
| LuaJIT `-joff` | Normal | 1474.09 ms | 22.20 ms | 1445.20 ms | 1439.00 ms | 13.8 MB | 5.0 KB | 2.80 ms as a whole process |  |
| LuaJIT (JIT) | Normal | 564.49 ms | 7.16 ms | 554.48 ms | 573.91 ms | 16.4 MB | 5.0 KB | 2.52 ms as a whole process |  |

Wax takes 92% of Luau's interpreter's time here, for reference: D184 sets no goal.

## 1,000 patrolling scripts

Tests: loading, pausing, footprint. Each script is loaded from its own copy of the same text and paused in its patrol; then every one is resumed 100 times, and then a procedure of each is called 100 times. Purpose isolates pausing: one script, resumed 1000000 times. Each row is 10 whole processes. Loading is timed three ways: every script from a text of its own, so that nothing compiled is reused; every script from the same text, where Wax reuses what it compiled, and the other engines compile once and make each script from that; and every script from a compiled file of its own, a `.waxc` for Wax and `string.dump`'s bytecode, as `luajit -b` writes it, for LuaJIT (D171). Wax frees each script loaded from a text or a file of its own inside its timing, before loading the next.

| Engine | Kind | Load, each from its own text | Load, each from the same text | Load, each from a compiled file (D141) | Resume, each | Call, each | Memory, each script | Peak memory | Notes |
|---|---|---|---|---|---|---|---|---|---|
| Wax | Purpose | 64.97 µs (±8.04 µs, least 55.33 µs) | 16.81 µs (±2.85 µs, least 14.00 µs) | 11.73 µs (±8.88 µs, least 8.17 µs) | 19 ns (±0 ns, least 19 ns) | 38 ns (±0 ns, least 38 ns) | 512 B | 4.3 MB | counted by Wax |
| Luau (interpreter) | Purpose | 11.25 µs (±958 ns, least 9.54 µs) | 17.55 µs (±2.20 µs, least 14.46 µs) | ? | 42 ns (±1 ns, least 40 ns) | 20 ns (±1 ns, least 19 ns) | 3.0 KB | 4.9 MB | the engine's own heap |
| LuaJIT `-joff` | Purpose | 5.00 µs (±3.23 µs, least 3.00 µs) | 7.10 µs (±1.20 µs, least 5.00 µs) | 1.20 µs (±422 ns, least 1.00 µs) | 22 ns (±1 ns, least 20 ns) | 15 ns (±2 ns, least 13 ns) | 1.2 KB | 1.9 MB | the engine's own heap |
| LuaJIT (JIT) | Purpose | 3.80 µs (±789 ns, least 3.00 µs) | 6.30 µs (±1.64 µs, least 4.00 µs) | 1.00 µs (±471 ns, least 0 ns) | 13 ns (±0 ns, least 12 ns) | 0 ns (±0 ns, least 0 ns) | 1.2 KB | 2.2 MB | the engine's own heap |
| Node `--jitless` | Purpose | 34.95 µs (±3.11 µs, least 27.25 µs) | 36.72 µs (±1.24 µs, least 35.17 µs) | ? | 58 ns (±1 ns, least 55 ns) | 30 ns (±1 ns, least 30 ns) | 0 B | 45.9 MB | the engine's own heap |
| Node (JIT) | Purpose | 35.78 µs (±18.37 µs, least 19.25 µs) | 37.80 µs (±1.74 µs, least 35.33 µs) | ? | 9 ns (±0 ns, least 8 ns) | 2 ns (±0 ns, least 2 ns) | 0 B | 53.2 MB | the engine's own heap |
| Wax | Normal | 4.59 µs (±57 ns, least 4.50 µs) | 158 ns (±14 ns, least 143 ns) | 544 ns (±13 ns, least 528 ns) | 20 ns (±0 ns, least 20 ns) | 38 ns (±0 ns, least 38 ns) | 512 B | 10.4 MB | counted by Wax |
| Luau (interpreter) | Normal | 4.87 µs (±134 ns, least 4.72 µs) | 183 ns (±10 ns, least 171 ns) | ? | 34 ns (±2 ns, least 32 ns) | 18 ns (±1 ns, least 17 ns) | 2.0 KB | 6.2 MB | the engine's own heap |
| LuaJIT `-joff` | Normal | 1.81 µs (±32 ns, least 1.77 µs) | 186 ns (±9 ns, least 174 ns) | 291 ns (±14 ns, least 278 ns) | 27 ns (±1 ns, least 26 ns) | 15 ns (±2 ns, least 13 ns) | 1.0 KB | 5.2 MB | the engine's own heap |
| LuaJIT (JIT) | Normal | 1.85 µs (±30 ns, least 1.80 µs) | 353 ns (±10 ns, least 340 ns) | 524 ns (±17 ns, least 496 ns) | 96 ns (±5 ns, least 91 ns) | 104 ns (±3 ns, least 101 ns) | 1.0 KB | 6.0 MB | the engine's own heap |
| Node `--jitless` | Normal | 1.14 µs (±17 ns, least 1.10 µs) | 670 ns (±28 ns, least 638 ns) | ? | 52 ns (±2 ns, least 50 ns) | 24 ns (±1 ns, least 23 ns) | 643 B | 48.8 MB | the engine's own heap |
| Node (JIT) | Normal | 1.11 µs (±16 ns, least 1.08 µs) | 669 ns (±16 ns, least 641 ns) | ? | 22 ns (±0 ns, least 21 ns) | 6 ns (±1 ns, least 5 ns) | 643 B | 56.0 MB | the engine's own heap |
| Wax | Ceil.source | 4.54 µs (±97 ns, least 4.43 µs) | 170 ns (±15 ns, least 146 ns) | 554 ns (±27 ns, least 531 ns) | 20 ns (±0 ns, least 20 ns) | 38 ns (±1 ns, least 37 ns) | 512 B | 10.4 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.machine | 4.55 µs (±41 ns, least 4.46 µs) | 159 ns (±10 ns, least 149 ns) | 539 ns (±12 ns, least 521 ns) | 20 ns (±1 ns, least 20 ns) | 37 ns (±1 ns, least 37 ns) | 512 B | 10.4 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.program | 3.92 µs (±96 ns, least 3.82 µs) | 145 ns (±8 ns, least 131 ns) | 471 ns (±16 ns, least 445 ns) | 17 ns (±0 ns, least 17 ns) | 34 ns (±0 ns, least 34 ns) | 512 B | 10.1 MB | counted by Wax; the Normal program stands in |
| Wax | Ceil.machine.program | 3.98 µs (±52 ns, least 3.88 µs) | 148 ns (±8 ns, least 133 ns) | 484 ns (±18 ns, least 455 ns) | 17 ns (±0 ns, least 17 ns) | 34 ns (±0 ns, least 33 ns) | 512 B | 10.1 MB | counted by Wax; the Normal program stands in |
| Luau (interpreter) | Ceil.source | 4.97 µs (±371 ns, least 4.65 µs) | 193 ns (±14 ns, least 177 ns) | ? | 34 ns (±2 ns, least 33 ns) | 18 ns (±0 ns, least 17 ns) | 2.0 KB | 6.3 MB | the engine's own heap; the Normal program stands in |
| LuaJIT `-joff` | Ceil.source | 1.81 µs (±39 ns, least 1.76 µs) | 180 ns (±5 ns, least 173 ns) | 288 ns (±14 ns, least 271 ns) | 28 ns (±0 ns, least 27 ns) | 16 ns (±3 ns, least 14 ns) | 1.0 KB | 5.2 MB | the engine's own heap; the Normal program stands in |
| LuaJIT (JIT) | Ceil.source | 1.83 µs (±25 ns, least 1.80 µs) | 364 ns (±39 ns, least 346 ns) | 497 ns (±48 ns, least 369 ns) | 95 ns (±4 ns, least 89 ns) | 103 ns (±5 ns, least 100 ns) | 1.0 KB | 6.1 MB | the engine's own heap; the Normal program stands in |
| Node `--jitless` | Ceil.source | 1.15 µs (±18 ns, least 1.12 µs) | 672 ns (±15 ns, least 650 ns) | ? | 50 ns (±1 ns, least 48 ns) | 24 ns (±1 ns, least 23 ns) | 643 B | 48.8 MB | the engine's own heap; the Normal program stands in |
| Node (JIT) | Ceil.source | 1.12 µs (±18 ns, least 1.10 µs) | 670 ns (±8 ns, least 657 ns) | ? | 21 ns (±1 ns, least 21 ns) | 7 ns (±1 ns, least 6 ns) | 643 B | 56.0 MB | the engine's own heap; the Normal program stands in |

## What Wax's checks cost (Purpose)

D58 asks for the cost of Wax's checks to be measured, not guessed. Each row runs a Normal program on a build of the VM with one kind of check left out. Those builds exist only for this table: a script never runs without its checks (D17).

| Benchmark | With every check | Without the-float-check |
|---|---|---|
| `fib(32)`, recursive | 31.88 ms | 31.79 ms (-0.3%) |
| n-body, 100,000 steps | 53.80 ms | 48.23 ms (-10.4%) |
| spectral-norm, size 200 | 18.00 ms | 16.73 ms (-7.0%) |
| fannkuch-redux, 9 | 98.51 ms | 99.90 ms (+1.4%) |
| word count, 500,000 words | 24.47 ms | 24.60 ms (+0.5%) |
| text building, 20,000 joins | 350.73 µs | 339.81 µs (-3.1%) |
| binary-trees, depth 14 | 102.45 ms | 103.49 ms (+1.0%) |

## The big number types against Python (D155, D159), Normal

Python's built-ins are the bar: `int` for `HugeWhole`, and `decimal` for `Decimal` (set to decimal128's rules) and `HugeDecimal` (with room for every digit, so it's exact). `gmpy2`, Python's binding to GMP, is shown for reference, with no target; it has no decimal type, so it runs the `HugeWhole` programs only. The `Float` row shows what exactness costs.

| Program | Wax mean | Wax deviation | Wax least | Wax peak memory | Python mean | Python least | `gmpy2` mean |
|---|---|---|---|---|---|---|---|
| `HugeWhole`: 3000 factorial, 9,131 digits | 1.36 ms | 17.87 µs | 1.34 ms | 4.0 MB | 1.58 ms | 1.56 ms | 294.34 µs |
| `HugeWhole`: an idle game's gold over 20,000 ticks, upgrades doubling it, 604 digits | 1.40 ms | 15.02 µs | 1.38 ms | 3.7 MB | 1.53 ms | 1.50 ms | 1.11 ms |
| `Decimal`: 1,000,000 prices summed with tax, then split three ways | 115.18 ms | 800.44 µs | 113.96 ms | 3.1 MB | 165.54 ms | 164.90 ms | – |
| `Decimal`: 1,000,000 days of interest compounding, a cent put in each day | 73.53 ms | 382.00 µs | 72.99 ms | 3.1 MB | 85.26 ms | 84.50 ms | – |
| `HugeDecimal`: 2,000 years of exact 5% interest, 4,048 digits | 440.16 µs | 15.34 µs | 410.62 µs | 3.7 MB | 898.71 µs | 864.79 µs | – |
| `HugeDecimal`: the money sums, kept exactly | 94.72 ms | 1.93 ms | 90.17 ms | 3.1 MB | 164.34 ms | 163.52 ms | – |
| the money sums in `Float`s, as a yardstick | 10.23 ms | 80.55 µs | 10.13 ms | 3.0 MB | – | – | – |

## Door calls through C (D136, D152), Purpose

A loop calling a host door 1,000,000 times, each call handing it two whole numbers it multiplies and adds to a total; the time is the best of seven runs, divided by the calls. Wax's door is written in C, through Wax's C API (`crates/wax-c/tests/api_test.c`), and in Rust, which the C API aims to match. `LuaJIT`'s is a C function registered with its C API, reading its numbers with `luaL_checkinteger`, as Wax's door checks their kinds (`bench/drivers/doors.luajit.c`). Luau's C library isn't installed here, so it has no row.

| Engine | Door written in | Each call | Notes |
|---|---|---|---|
| Wax | C | 13 ns | |
| Wax | Rust | 8 ns | |
| LuaJIT `-joff` | C | 7 ns | |
| LuaJIT (JIT) | C | 7 ns | |
