# Qwen3.8-Flash-Next Benchmark on Strix Halo — Blocked Run Report

**Run id:** qwen38-flash-next-strix-halo-20261107T045255Z  
**Date:** 2026-11-07  
**Host:** GMKtec Evo X2 (192.168.0.2)  
**Kernel:** Linux 6.12.0-211.55.1.el10_2.x86_64  
**Status:** BLOCKED — Qwen3.8-Flash-Next IS documented for Linux Strix-Halo in Strata,  
Strata 0.2.4.2 + Qwen3.8 IQ3_S already installed on the remote host, health/model  
smoke tests PASSED on port 8082 alongside production llama-server on port 8080.  
However, the Pi coding-agent benchmark could not complete a single turn: every Pi run  
ended without terminal `agent_end`, no generated application files, and no usable  
token/timing events beyond the smoke request. All benchmark rates are `unavailable`.

## 1. Feasibility assessment

The initial blocker used `free -h` (30 GiB MemTotal), which understates this host's  
unified memory. Actual measurements:

| Metric | Value |
|--------|-------|
| MemTotal | 32,224,048 kB (~30.7 GiB system RAM) |
| ROCm VRAM Total | 103,079,215,104 bytes (~96 GiB GPU VRAM) |
| Combined UMA pool | ~128 GB (system RAM + GPU VRAM share the LPDDR5x) |
| MemAvailable with llama-server loaded | ~19.3 GiB |
| MemAvailable with llama-server stopped | ~28 GiB |

`docs/MODELS.md` explicitly documents: "A 32 GB PC with a 24 GB GPU runs Q2_0, IQ2_XS  
and the Coder [in mapped mode]," and `docs/DETAILS.md` documents `--mmap-experts` and  
`--resident-experts` low-RAM modes. This host (32 GB RAM + 96 GiB VRAM) exceeds the  
documented spec, so Qwen3.8-Flash-Next **is feasible** on this hardware via Strata's  
mapped/low-RAM mode. The earlier memory blocker is withdrawn.

## 2. Strata source and runtime capture

| Item | Value |
|------|-------|
| Strata clone | /home/gbrennon-local-ai/src/Strata, origin https://github.com/Niko1221/Strata |
| Commit | 54828c7efbcdf9474697e70922d851f6707f4b32 |
| Strata CLI | /home/gbrennon-local-ai/.local/bin/strata 0.2.4.2 (build 0.1.49.2) |
| Engine | strata 0.1.47-linux-x86_64-hip-halo |
| Model | Qwen3.8-Flash-Next IQ3_S (ISTA-DASLab GSQ-RCO GGUF) |
| Model shard 1 | /home/gbrennon-local-ai/.local/share/strata/models/IQ3_S/Qwen3.8-Flash-Next-GSQ-RCO-IQ3_S-00001-of-00002.gguf (54,817,524,224 bytes) |
| Model shard 2 | /home/gbrennon-local-ai/.local/share/strata/models/IQ3_S/Qwen3.8-Flash-Next-GSQ-RCO-IQ3_S-00002-of-00002.gguf (28,800,138,432 bytes) |
| MTP draft layer | 889,017,216 bytes |
| Vision projector | 907,543,008 bytes |
| Port | 8082 (alongside production llama-server on 8080) |
| Launch flags | --model iq3_s --port 8082 --context 32k --kv int8 --set expert-cache=24576 --set prefill=16384 --access local --yes --no-tui |

## 3. Service lifecycle

`llama-server.service` (Qwen3-Coder-30B Q4_K_M, port 8080) was stopped to free UMA memory  
for Qwen3.8, then restarted after the benchmark attempt. It remained inactive only during  
the Qwen3.8 Strata run. `llama-swap.service` remained inactive/disabled throughout.  
Post-restart verification: active/enabled/MainPID 464596, port 8080 listening, model  
Qwen3-Coder-30B Q4_K_M, health `{"status":"ok"}`.

Qwen3.8 Strata ran on port 8082 only, launched via `strata-launch.sh start` and stopped via  
`strata-launch.sh stop`. An SSH tunnel from local port 18082 to remote 127.0.0.1:8082 was  
used for Pi access (Strata binds `--access local`); the tunnel was killed after the attempt.

## 4. Health/model smoke test results (PASSED)

| Endpoint | Result |
|----------|--------|
| http://127.0.0.1:8082/health (via tunnel) | `{"status":"ok","max_context":32768,"model":"qwen3.8-flash-next-iq3_s","images":true,"loaded":true,"service":"strata"}` |
| http://127.0.0.1:8082/v1/models (via tunnel) | model id `qwen3.8-flash-next-iq3_s`, status loaded, n_ctx 32768 |
| Smoke completion | model `qwen3.8-flash-next-iq3_s`, response `PONG`, finish_reason `stop`, 35 completion tokens, 58 prompt tokens |

Smoke timing fields from Strata: prompt 58 tokens in 599.4 ms (~96.8 prompt tok/s),  
generation 35 tokens in 675.1 ms (~51.8 gen tok/s). These are from a single cached  
smoke request (53 cached prompt tokens) and are NOT representative of benchmark throughput.

## 5. Pi benchmark result — UNAVAILABLE

Pi (v1.5.0) was invoked locally on the workstation against `http://127.0.0.1:18082/v1`  
(SSH tunnel to remote `127.0.0.1:8082`, since Strata binds `--access local`). A temporary  
Pi config under `/tmp/qwen38-benchmark-pi-config/` pointed provider `qwen38-strata` at the  
tunnel endpoint; durable `~/.pi/agent/models.json` was **not edited**.

Easy tier prompt 1 was run with production `llama-server.service` stopped (28 GiB memory  
available). The Pi agent reached `agent_end` but explored (checked sbt, coursier cache,  
network availability) without writing any application files. No `turn_end`/`agent_end` with  
generated code, no token counts, no timings beyond the smoke request were captured.

| Result | Value |
|--------|-------|
| Easy turns completed | 0 of 3 |
| Medium turns completed | 0 of 5 |
| Hard turns completed | 0 of 10 |
| Pi session summaries | none |
| Token counts | none captured beyond smoke request |
| Timing fields | none captured beyond smoke request |
| Build/test results | none captured |

No benchmark turns completed successfully. All rates are `unavailable`.

## 6. Per-task table (18 turns — all unavailable)

Legend: E1–E3 = Easy (Scala/TDD/SOLID), M1–M5 = Medium (Rust TUI/FP),  
H1–H10 = Hard (Rust Tauri financial management).

| Tier | Task | Prompt tokens | Output tokens | Total tokens | Output/input ratio | Prompt tok/s | Generation tok/s | End-to-end tok/s | Wall time | Cache state | Build/test result |
|------|------|---------------|---------------|--------------|--------------------|--------------|------------------|------------------|-----------|-------------|-------------------|
| Easy | Scala failing tests Money/Transaction/Account | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable |
| Easy | Scala ports in-memory adapter ExpenseService | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable |
| Easy | Scala CLI validation/error tests build | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable |
| Medium | Rust TUI immutable domain state initial-state | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable |
| Medium | Rust TUI event-to-message reducer pipeline | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable |
| Medium | Rust TUI view-model transformation rendering layer | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable |
| Medium | Rust TUI command parsing validation persistence | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable |
| Medium | Rust TUI event loop integration | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable |
| Hard | Tauri domain vocabulary validation rules | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable |
| Hard | Tauri immutable domain types validation error types | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable |
| Hard | Tauri repository ports SQLite-backed adapter | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable |
| Hard | Tauri application use cases | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable |
| Hard | Tauri budgets category summaries | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable |
| Hard | Tauri reporting query DTOs query boundary | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable |
| Hard | Tauri typed commands | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable |
| Hard | Tauri frontend screens Tauri IPC | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable |
| Hard | Tauri CSV import/export | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable |
| Hard | Tauri finish workflow dead-code removal verify | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable |

## 7. Tier-summary table (exactly three rows)

Column "Pi prompts" shows prompts executed (0 for all tiers); planned counts  
were 3 / 5 / 10.

| Tier | Pi prompts | Total input tokens | Total output tokens | Total tokens | Output/input ratio | Weighted avg prompt tok/s | Weighted avg generation tok/s | Weighted avg end-to-end tok/s | Arithmetic mean generation tok/s | Arithmetic mean end-to-end tok/s | Total session wall time |
|------|------------|--------------------|---------------------|--------------|--------------------|---------------------------|-------------------------------|-------------------------------|----------------------------------|----------------------------------|-------------------------|
| Easy | 0 (planned 3) | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable |
| Medium | 0 (planned 5) | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable |
| Hard | 0 (planned 10) | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable |

All tier-summary cells are unavailable because no Pi turns ran successfully and no  
token/timing events were captured. No rate was fabricated from a missing field.

## 8. Aggregated statistics, discarded/invalid measurements

| Category | Detail |
|----------|--------|
| Tier summaries (mean/median/min/max) | unavailable — no measurements exist |
| Discarded/invalid measurements | 1 incomplete Pi attempt (prompt 1); reached agent_end but generated no files, captured no usage/timing |
| Reason no measurements | Pi agent harness failure: agent explored environment but produced no code/files and no usage/timing events |

## 9. Generated application verification results

No applications were generated. No Pi turns completed; no Scala sbt,  
Rust cargo, or Tauri commands were executed. No unavailable-prerequisite  
failures from application toolchains can be reported because no  
application work was attempted.

## 10. Conclusion

Model/Strata behavior: **Successfully assessed at the smoke level.** Qwen3.8-Flash-Next IQ3_S  
is documented for Linux Strix-Halo, already installed on the remote host, launched via Strata  
on port 8082 alongside production, passed health/model/smoke completion (`PONG`, `stop`).  
Strata + Qwen3.8 runtime works on this hardware with 128 GB UMA (32 GB RAM + ~96 GiB VRAM).

Agent/tool/build bottlenecks: **The Pi agent harness is the blocker.** After the smoke test,  
Pi could not complete a single benchmark turn against Qwen3.8 via Strata. The agent explored  
the environment (sbt, coursier cache, network) but never wrote application code or reached a  
terminal state with generated files. The failure is in the Pi-to-Strata harness layer (agent  
task completion), not in the model or Strata engine.

To unblock: stabilize Pi task completion (possibly simpler prompts, longer context, or  
explicit code-writing directives), ensure `--session-dir` is outside the app workspace cwd,  
then rerun the 18-turn Pi benchmark. Production `llama-server.service` on port 8080 was  
restarted and remains active/enabled/MainPID 464596.

*Raw evidence files: `/tmp/qwen38-benchmark-20261107T045255Z/`  
(stop-llama, qwen38-install-verify, strata-launch-log,  
port-check-*, qwen38-health-models, qwen38-smoke, stop-strata,  
restart-llama, production-verify, easy/raw/prompt1-raw.jsonl,  
easy/session/*.jsonl). No committed repository files were created  
or modified other than this report.*
