# Qwen4-35B-A3B deployment and benchmark report

Date: 2026-12-08
Host: `192.168.0.2` (GMKtec)

## Outcome

Qwen4-35B-A3B is running through `llama-server` from the b13084 candidate
build. The original v1.0.0 binary could not load the Qwen4 tokenizer
(`unknown pre-tokenizer: qwen4`), so the service was moved to the b13084
binary that contains the required Qwen4 support.

The live service is healthy on loopback port `8080`; `/v1/models` advertises
the Qwen4 GGUF model. Qwen4 reasoning mode is enabled in the service unit so
OpenAI-compatible chat requests do not force `enable_thinking=false`.

## Verified deployment evidence

- Candidate binary: `/opt/llama.cpp-b13084/build-hip/bin/llama-server`
- Candidate direct-load smoke test: passed; model loaded and listened on
  `127.0.0.1:18080`
- Production service: `llama-server` active
- Health endpoint: `http://127.0.0.1:8080/health` passed
- Model endpoint: `/v1/models` advertises the Qwen4 shard path
- Existing llama service backup:
  `/etc/systemd/system/llama-server.service.qwen3-backup`
- Pi/OMP registration: model id `Qwen4-35B-A3B-GGUF`, context `131072`,
  reasoning enabled

## Qwen4 benchmark

Six fresh `/completion` requests were run with prompt cache disabled and
`n_predict=96`:

| Metric | Minimum | Average | Maximum |
|---|---:|---:|---:|
| Prompt processing (tokens/s) | 90.5287 | 149.9856 | 239.8407 |
| Generation (tokens/s) | 28.3251 | 38.6153 | 40.7338 |

The detailed benchmark rows remain in the local benchmark log used during the
run.

## Delegated projects

Both projects were generated through the live Qwen4 service and independently
verified after delegation:

- Rust + Ratatui: `examples/qwen4-pi-rust/`
  - `cargo test` passed
  - `cargo build --release` passed
  - Uses a domain/application/infrastructure/presentation split and a Ratatui
    terminal UI.
- Scala 3 + Lanterna: `examples/qwen4-omp-scala/`
  - `scala-cli test .` passed
  - `scala-cli compile .` passed
  - Uses a domain/application/adapter split and a Lanterna terminal UI.
  - The interactive UI is designed to exit on `q` or Escape; non-interactive
    stdin piping does not terminate the terminal backend reliably, so the
    compile/test gates are the authoritative automated checks.

## Caveat

The live unit was changed directly on the GMKtec during this deployment. The
repository's Ansible source still requires the corresponding b13084/Qwen4
service configuration to be made canonical before a future redeploy; do not
overwrite the live unit with the old v1.0.0/`--reasoning off` settings.
