# Strata DeepSeek-V4.1-Flash Benchmark on Strix Halo — Blocked Run Report

**Run id:** 20261107T013011Z-deepseek-v41-flash
**Date:** 2026-11-07  
**Host:** GMKtec Evo X2 (192.168.0.2)  
**Kernel:** Linux 6.12.0-211.55.1.el10_2.x86_64  
**Status:** BLOCKED — no official DeepSeek-V4.1-Flash Linux Strix-Halo  
runtime/artifact available. No benchmark turns were executed, no service was  
stopped, and no model was downloaded. All rates are `unavailable`.

## 1. Reason for blocking

The approved plan (step 3: resolve and verify the exact DeepSeek artifact  
before touching the service) requires an official GGUF/documented artifact  
whose model identity is exactly DeepSeek-V4.1-Flash, resolvable from Strata's  
documentation and the model publisher's primary artifact page, before any  
service interruption.

`docs/STRIX_HALO.md` in the Strata clone states explicitly:

> Linux on Strix Halo has no DeepSeek engine package yet. WSL is not  
> supported: the AMD engines hang there.

DeepSeek V4.1-Flash runs through its own engine, `strata-dsv41`, with  
ISTA-DAS 1.75 bpw / 2.00 bpw / 2.25 bpw sets (239 GB / 257 GB / 274 GB  
downloads; ~197–280 GB free disk). The README documents Strix Halo DeepSeek  
support as Windows-only (tested driver: AMD Adrenalin 26.10.1); Linux on  
Strix Halo packages only Qwen-style GGUFs via the generic HIP engine.

Under the plan's contingency, no official compatible DeepSeek-V4.1-Flash  
artifact/engine exists for Linux on this hardware. Per the plan:

- The model was not downloaded.
- The existing `llama-server.service` was not stopped.
- No different model was substituted.

No pre-existing repository files were changed by this work. The only repository
change is this new report file itself; no remote host, service, model, or
configuration was changed.

## 2. Baseline captured before block (read-only only)

Artifact directory: `/tmp/strata-deepseek-v41-flash-20261107T013011Z-deepseek-v41-flash/`

| Item | Value |
|------|-------|
| Repository | /home/gbrennon/Documents/repos/gbrennon/ai-server, branch main...origin/main |
| Ambient pre-existing repository changes (not from this benchmark) | Modified profiles/gmktec-evo-x2.yml; untracked Account.scala, AccountTest.scala, class/tasty files, transactions.json, docs/performance/partial-report-2026-10-31.md, profiles/gmktec-evo-x2.yml.bak.ctx65536, profiles/gmktec-evo-x2.yml.bak.qwen3 |
| Remote host | 192.168.0.2; Mem 30 GiB total / 7.5 GiB free / 19 GiB available; Swap 15 GiB; root 3.6 GiB free (95% used), /home 885 GiB free |
| Exact llama.cpp unit | llama-server.service, active/running, MainPID 304552, user llamacpp, cgroup /system.slice/llama-server.service |
| Unit enabled state | UnitFileState=enabled; LoadState=loaded, ActiveState=active, SubState=running |
| Unit fragment | /etc/systemd/system/llama-server.service (read-only captured via systemctl cat) |
| Production model path | /var/lib/llama.cpp/models/Qwen3-Coder-30B-A3B-Instruct-Q4_K_M.gguf |
| Production model metadata | Q4_K - Medium, n_params 30,532,122,624, size 18,550,716,416 bytes, n_ctx 131072 |
| Health endpoint | http://127.0.0.1:8080/health -> {"status":"ok"} |
| Model endpoint | http://127.0.0.1:8080/v1/models lists only the production Qwen3-Coder-30B model id |
| llama-swap.service | inactive / disabled — untouched throughout |
| strata-server.service | exists but disabled/disabled — read-only only |

Note: observed system RAM is 30 GiB (7.5 GiB free), not the 128 GiB/96 GiB  
VRAM budget assumed in the plan. ROCm-visible VRAM was not separately probed  
because the artifact/runtime prerequisite already fails before that step  
becomes relevant.

Full production process command line (saved in raw artifact  
`service-ownership.txt`):

```
/opt/llama.cpp/build-hip/bin/llama-server --model
/var/lib/llama.cpp/models/Qwen3-Coder-30B-A3B-Instruct-Q4_K_M.gguf --host
0.0.0.0 --port 8080 --ctx-size 131072 --threads 16 -ngl 999 --device ROCm0
--flash-attn on --cache-type-k q8_0 --cache-type-v q8_0 --split-mode layer
--parallel 1 --reasoning off --temp 0.2 --repeat-penalty 1.1 --repeat-last-n
512 --frequency-penalty 0.1 --n-predict 4096
```

It references `/opt/llama.cpp/build-hip/bin/llama-server`, model Qwen3-Coder-  
30B Q4_K_M, port 8080, ctx-size 131072, `--device ROCm0`, `--parallel 1`,  
`--reasoning off`, `--flash-attn on`, `--cache-type-k q8_0`, `--cache-type-v  
q8_0`, `--split-mode layer`, `-ngl 999`, `--threads 16`.

## 3. Strata source capture

| Item | Value |
|------|-------|
| Clone location | /home/gbrennon-local-ai/src/Strata (outside the ai-server repository) |
| Origin | https://github.com/Niko1221/Strata (fetch and push) |
| Branch/status | main...origin/main, clean working tree — not reset, pulled, or modified |
| Commit | 54828c7efbcdf9474697e70922d851f6707f4b32 |

Documentation read: README.md (DeepSeekV4.1-Flash section), docs/STRIX_HALO.md  
(full), linked DEEPSEEK41.md via the Strix Halo page. No build was performed  
because no compatible Linux Strix-Halo DeepSeek engine exists.

## 4. Service lifecycle

No service lifecycle action was taken. llama-server.service remained  
active/enabled for the entire run; it was never stopped, disabled, masked,  
or edited. llama-swap.service remained inactive/disabled. Restoration is  
N/A because no stop occurred.

## 5. Per-task table (18 turns — all unavailable)

Legend: E1–E3 = Easy (Scala/TDD/SOLID), M1–M5 = Medium (Rust TUI/FP),  
H1–H10 = Hard (Rust Tauri financial management). All cells unavailable  
because no Pi session ran.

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

No Pi session was started; no Pi events, token counts, timings, cache state,  
or build/test results exist.

## 6. Tier-summary table (exactly three rows)

Column "Pi prompts" shows prompts executed (0 for all tiers); planned counts  
were 3 / 5 / 10.

| Tier | Pi prompts | Total input tokens | Total output tokens | Total tokens | Output/input ratio | Weighted avg prompt tok/s | Weighted avg generation tok/s | Weighted avg end-to-end tok/s | Arithmetic mean generation tok/s | Arithmetic mean end-to-end tok/s | Total session wall time |
|------|------------|--------------------|---------------------|--------------|--------------------|---------------------------|-------------------------------|-------------------------------|----------------------------------|----------------------------------|-------------------------|
| Easy | 0 (planned 3) | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable |
| Medium | 0 (planned 5) | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable |
| Hard | 0 (planned 10) | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable | unavailable |

All tier-summary cells are unavailable because no Pi turns ran and no  
token/timing events were captured. No rate was fabricated from a missing  
field.

## 7. Aggregated statistics, discarded/invalid measurements

| Category | Detail |
|----------|--------|
| Tier summaries (mean/median/min/max) | unavailable — no measurements exist |
| Discarded/invalid measurements | none (no measurements were taken) |
| Reason no measurements | Prerequisite failure: no official Linux Strix-Halo DeepSeek artifact/runtime; plan contingency prohibits substitution or service interruption |

## 8. Generated application verification results

No applications were generated. No Pi turns ran; no Scala sbt, Rust cargo,  
or Tauri commands were executed. No unavailable-prerequisite failures from  
application toolchains can be reported because no application work was  
attempted.

## 9. Conclusion

Model/Strata behavior: Cannot be assessed. No DeepSeek-V4.1-Flash model was  
loaded through Strata on this host. docs/STRIX_HALO.md explicitly states that  
Linux on Strix Halo has no DeepSeek engine package yet, and the README lists  
DeepSeek Strix support as Windows-only. The artifact/runtime prerequisite  
therefore cannot be satisfied on this machine with the current Strata commit  
54828c7e.

Agent/tool/build bottlenecks: None were reached because the block occurs  
before build, launch, Pi configuration, or any service interruption.  
llama-server.service (Qwen3-Coder-30B Q4_K_M, port 8080) remained  
active/enabled and healthy ({"status":"ok"}) throughout; llama-swap.service  
remained inactive/disabled.

To unblock: Obtain an official Linux Strix-Halo strata-dsv41 engine package  
(ROCm 7.14.1, gfx1151) and a compatible DeepSeek-V4.1-Flash artifact set,  
then resume at plan step 3 with the baseline already recorded. Until then,  
no DeepSeek-V4.1-Flash benchmark can run on this hardware without violating  
the plan's no-substitution, no-unsupported-engine, and no-service-  
interruption rules.

*Raw evidence files:
`/tmp/strata-deepseek-v41-flash-20261107T013011Z-deepseek-v41-flash/`
(remote-inventory, service-ownership, baseline-http, final-service-state,  
final-http, strata-source, strata-strix-halo, strata-strix-halo-deepseek).  
No committed repository files were created or modified other than this  
report.*
