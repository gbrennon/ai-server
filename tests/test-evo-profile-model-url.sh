#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PROFILE="${ROOT}/profiles/gmktec-evo-x2.yml"
for expected in \
  'llamacpp_version: v1.0.0' \
  'llamacpp_hip_architecture: gfx1151' \
  'llamacpp_install_dir: /opt/llama.cpp-v1.0.0' \
  'llamacpp_build_dir: /opt/llama.cpp-v1.0.0/build-hip' \
  'llamacpp_git_depth: 0' \
  'llamacpp_build_is_dev: false'; do
  if ! grep -qxF "${expected}" "${PROFILE}"; then
    echo "EVO X2 profile must contain exactly: ${expected}" >&2
    exit 1
  fi
done


# Folded YAML scalars insert spaces at line breaks. The model URL must be one
# uninterrupted URL because the Ansible curl command consumes it as one arg.
url="$(awk '/^llamacpp_model_url:/ {print $2; exit}' "${PROFILE}")"
if [[ "${url}" != https://*.gguf ]]; then
  echo 'EVO X2 model URL must be one uninterrupted .gguf URL' >&2
  exit 1
fi

echo 'PASS'
