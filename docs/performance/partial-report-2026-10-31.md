# Partial Report: Coding Agent Token Rate & Performance on GMKtec EVO-X2

**Date:** 2026-10-31
**Hardware:** GMKtec EVO-X2 (AMD Ryzen AI Max+ 395, Radeon 8060S / `gfx1151`, 128 GB UMA)
**Model Under Test:** Qwen3-Coder-30B-A3B-Instruct (`Q4_K_M` / `q8_0` KV cache, ROCm/HIP)
**Target Workload:** Real-world coding agent tasks (Pi and OMP harnesses)

---

## 1. Executive Summary

Despite high hardware specifications (128 GB UMA, Ryzen AI Max+ 395), **observed agent
token rates during real development tasks collapse from ~70 tok/s (raw short decode) down to
0.5 – 3.8 tok/s (effective turn throughput)**.

The issue is **not** that the model has degraded or that GPU compute has stalled. Rather:
1. **Prefill & Attention Dominance:** Real agent turns inject massive system prompts, tool
   schemas, and full file contents (8K–65K+ tokens). ROCm prefill on long contexts takes
   25–90+ seconds before the first token is generated.
2. **Context Growth Penalty:** As agent history expands with tool results, raw generation speed
   drops from ~70 tok/s (under 64 tokens) to 14–28 tok/s (under moderate context), and effective
   end-to-end throughput drops to 0.5–3.8 tok/s under heavy context.
3. **Agent Trajectory Amplification:** In real coding tasks (such as Rust or Scala
   implementations), agents can enter read-fail-retry loops (e.g. 81 failed edits across 83
   attempts in historical runs), turning a 5-minute task into hours of high-context prefill.

---

## 2. Measured Token Rates Comparison

| Context / Workload Type | Prompt | Gen Tok | Decode tok/s | Turn tok/s | Turn Wall Time |
|---|---:|---:|---:|---:|---:|
| **Raw Short Benchmark** | 40--64 | 30--48 | **70.1** | ~60--70 | < 1 s |
| **Direct API Reference** | 41 | 42 | **11.6--14.2** | ~11.6 | ~3.6 s |
| **Agent: Light Turn** | 500--2K | 50--150 | **14--28** | **8--15** | 4--10 s |
| **Agent: Heavy Turn** | 8K--32K+ | 100--400 | **12--18** | **0.5--3.8** | **28--104 s** |

### Contrasting Benchmarks vs. Real Usage
- **Short Decode Baseline:** Clean microbenchmarks report ~70 tok/s because prompt evaluation is
  instantaneous (<50 ms for 40 tokens) and memory bandwidth is not saturated by long KV caches.
- **Direct API Baseline:** Isolated single-turn chat completion without multi-turn history runs
  at ~11.6–14 tok/s generation with ~123 tok/s prompt processing.
- **Agent Working Reality:** A single agent turn does not start from zero; it re-evaluates or
  reads large prompt context. At t = 28s to 104s per turn, the user experiences an agonizingly
  slow output rate (<4 tok/s).


### 2.1 Today's Live Daemon Measurements (Financial Management Task)

Telemetry recorded from today's active agent runs shows how token rates shift as
context and prompt sizes vary:

- **High Cache Hit, Small Input (omp-financial-session3):**
  - `in: 30, out: 58, cache: 30K, t: 0.2s` -> **26.9 tok/s**
  - `in: 126, out: 562, cache: 35K, t: 0.5s` -> **24.3 tok/s**
  - `in: 113, out: 99, cache: 30K, t: 0.4s` -> **26.7 tok/s**
- **Moderate Context / Larger Input:**
  - `in: 707, out: 78, cache: 31K, t: 1.3s` -> **19.6 tok/s**
  - `in: 1.4K, out: 40, cache: 34K, t: 3.0s` -> **9.4 tok/s**
  - `in: 1.9K, out: 102, cache: 25K, t: 2.9s` -> **14.5 tok/s**
- **Heavy Context & Degraded Turns (omp-financial-session2):**
  - `in: 261, out: 592, cache: 42K, t: 24.9s` -> **7.3 tok/s**
  - `in: 55, out: 93, cache: 43K, t: 14.3s` -> **3.1 tok/s**
  - Extended stall turns at 43K cache: `t: 1003.8s` and `1012.0s` -> **0.1 tok/s**
    (indicative of reasoning hangs or socket timeout retries)
---

## 3. Findings Across Agent Harnesses (Pi & OMP)

### Pi Agent
- **Failure Mode:** Tool-call syntax / locator errors (e.g. stale exact-text replacement).
- **Impact on Speed:** The model repeatedly re-reads files (700+ lines) and re-attempts edits.
  Because each attempt appends failure output to the context, every subsequent turn is longer
  and slower to prefill than the last.
- **Observed Behavior:** In a recorded session, Pi took ~4 hours for 178 model turns, with
  81 failed edits out of 83 attempts.

### OMP Agent
- **Failure Mode:** Injected file context + delegation overhead.
- **Impact on Speed:** Automatic file mentions inject hundreds of lines on turn 1, leading to a
  32.8-second Time-To-First-Token (TTFT).
- **Subagent Amplification:** Spawning multiple scout subagents on a single-slot local model
  serializes prompt evaluation and saturates GPU memory bandwidth, leading to long idle waits.

---

## 4. Hardware & Power State

- **Platform:** GMKtec EVO-X2, AMD Radeon 8060S (`gfx1151`), ROCm 6.x / 7.x backend.
- **Idle Power / Temp:** ~9 – 12 W package power, 40 – 53 °C edge temperature.
- **Under Workload:** Package power reaches 90 – 135 W. At sustained load, temperatures rise to
  85 – 95 °C (critical trip is 110 °C).
- **KV Cache & Memory:** In single-slot mode (`--parallel 1`) with `q8_0` KV cache, memory fits
  safely within the 128 GB unified RAM pool, avoiding kernel freeze / OOM. However, compute
  latency on large KV evaluation remains the core throughput limit.

---

## 5. Key Conclusion

> **Agent turns with large prompts collapse to single-digit tokens/second because prefill
> latency and long-context KV attention dominate the turn duration, not because the model's
> raw decode engine slowed down.**

To achieve acceptable agent responsiveness on this hardware:
1. **Trim Agent Prompt Bloat:** Restrict automatic file injection; read bounded snippets rather
   than entire multi-thousand-line files.
2. **Circuit-Break Failed Edits:** Stop immediately after 2 failed edits instead of entering
   infinite read-fail-retry loops.
3. **Model Tiering:** Use smaller, high-throughput models (e.g., Qwen2.5-Coder 1.5B/7B running
   at 40–135 tok/s) for routine exploration, scouting, and lightweight edits, reserving larger
   30B models for architecture decisions.
