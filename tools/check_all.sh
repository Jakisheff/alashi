#!/bin/bash
# Локальный набор проверек перед PR. Одна команда вместо пяти.
# SBF-сборка и тесты программы alashi сюда НЕ входят: они требуют
# cargo-build-sbf 4.1.0 (tools/build_sbf.sh) и отдельного прогона;
# зелёный этот скрипт не заменяет их для правок программы.
set -euo pipefail
cd "$(dirname "$0")/.."

fail() { printf 'FAIL: %s\n' "$1" >&2; exit 1; }
step() { printf '\n== %s\n' "$1"; }
skipped=""

step "rules (юнит-тесты правил)"
cargo test --locked -p alashi-rules || fail "alashi-rules"

step "arena (юнит + http e2e; npm-зависимости ставятся тестами сами)"
cargo test --locked --manifest-path arena/Cargo.toml || fail "arena"

step "indexer"
cargo test --locked --manifest-path indexer/Cargo.toml || fail "indexer"

step "bots compile"
cargo build --locked --manifest-path bots/Cargo.toml || fail "bots"

step "cargo check программы alashi (компиляция без SBF-тестов)"
cargo check --locked -p alashi || fail "cargo check alashi"

step "rules-wasm freshness (ADR-001 D3: закоммиченный WASM обязан совпадать с rules/src/constants.rs)"
(cd frontend && node --experimental-strip-types --no-warnings scripts/rules-wasm-check.ts) || fail "rules-wasm-check"

step "egress-proxy tests (receipts, budget, secrets boundary)"
(cd tools/egress-proxy && node --test server.test.mjs) || fail "egress-proxy"

# The falsify commitment (.falsify_state.json) is local git-ignored state made by
# `python3 tools/falsify/harness.py commit`; a fresh clone has none, so the step is skipped and reported.
if [ -f .falsify_state.json ]; then
    step "falsify harness selfcheck (мутационная стойкость батареи по commitment-seed)"
    python3 tools/falsify/harness.py selfcheck || fail "falsify-selfcheck"
else
    printf 'falsify: нет локального commitment (.falsify_state.json), пропускаю (python3 tools/falsify/harness.py commit)\n'
    skipped="$skipped falsify-selfcheck"
fi

step "agent config lint (AGENTS.md budget, SKILL.md manifests)"
python3 tools/lint_agent_configs.py || fail "lint_agent_configs"

step "sbf gate self-test"
python3 tools/test_sbf_gate.py || fail "test_sbf_gate"

step "eval report reproduction"
python3 tools/test_eval_report.py || fail "test_eval_report"

if [ -d frontend/node_modules ]; then
    step "frontend typecheck"
    (cd frontend && npm run typecheck) || fail "typecheck"
    step "frontend build"
    (cd frontend && npm run build) || fail "build"
else
    printf 'frontend: node_modules отсутствует, пропускаю (npm ci --prefix frontend)\n'
    skipped="$skipped frontend-typecheck-build"
fi

printf '\nALL LOCAL CHECKS GREEN\n'
[ -z "$skipped" ] || printf 'Пропущено (нет локального состояния):%s\n' "$skipped"
printf 'Не покрыто здесь: SBF-сборка и тесты программы (bash tools/build_sbf.sh, затем bash tools/sbf_gate.sh и cargo test --locked -p alashi), gitleaks, RustSec-аудит (CI).\n'
