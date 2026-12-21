#!/usr/bin/env bash
# Gate `obs.instrument.coverage`: confirma a decisão declarada de não haver runtime de telemetria.
set -euo pipefail
if rg -n 'auy_trace!|auy_trace_result!' crates/html-auy/src >/dev/null 2>&1; then
  echo "instrumentação encontrada; atualize MODULE.md e os gates obs.*" >&2
  exit 1
fi
if rg -n 'tracing::|telemetry_auy' crates/html-auy/Cargo.toml crates/html-auy/src >/dev/null 2>&1; then
  echo "dependência de telemetria no crate público; regra dura 13" >&2
  exit 1
fi
echo "instrumentation: no runtime telemetry (documented not_run)"
