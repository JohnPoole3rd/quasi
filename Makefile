# Makefile — root task wrapper for quasi (phase 0).
#
# Thin, script-first wrappers around the repo's existing entry points; the
# scripts stay the source of truth, so `make X` and `sh <script>` behave
# identically. Generated output: cargo artifacts land under target/ (root
# workspace) and spikes/reproof/target/ (the spike is a standalone crate,
# not a workspace member); docs-check scratch under scripts/out/ +
# *.docs-check.log — both covered by the root .gitignore. Two targets also
# produce data the .gitignore does not (deliberately): the spike writes
# .work/ scratch under spikes/reproof/ (d7-fallback log on a gate miss) and
# bench appends results/<tag>.tsv — committed result data by design
# (deterministic, tracked per docs/49-naming-conventions.md).
#
# Usage:
#   make            # show help
#   make check      # cargo check --workspace --all-targets
#   make test       # cargo test --workspace (needs gcc linker)
#   make docs       # docs-as-data CI gate (scripts/check-docs-as-data.sh)
#   make fmt-check  # source formatting gate (scripts/check-format.sh)
#   make links      # markdown cross-link gate (scripts/check-links.sh)
#   make corpus     # Layer-S corpus gate (scripts/check-corpus.sh)
#   make editors    # editor-asset gate (scripts/check-editors.sh = npm test)
#   make examples   # examples/ gate (examples/check-examples.sh)
#   make new-package  # scaffold a package (set PKG=name)
#   make harness    # syntax-eval harness (harness/run.sh)
#   make bench      # check+test wall-clock benchmark (bench/run.sh)
#   make build      # cargo build --workspace
#   make fixtures   # regenerate fixtures/monorepo (idempotent)
#   make spike      # incremental-reproof spike gate (spikes/reproof/run.sh)
#   make all        # check + test + docs + fmt-check + links + corpus + editors + examples + harness + bench
#   make clean      # cargo clean
#
# Pass-through variables (append extra flags to the wrapped script):
#   make bench  BENCH_ARGS="--samples 5 --strict"
#   make harness HARNESS_ARGS=--check
#   make docs   DOCS_ARGS=-q
#   make fmt-check FMT_ARGS=-q
#   make links  LINKS_ARGS=-q
#   make corpus CORPUS_ARGS="-q --log scripts/out/corpus-check.log"
#   make spike  SPIKE_ARGS="--samples 3"
#   make new-package PKG=my-service [NEWPACKAGE_ARGS="--force"]

SHELL := /bin/sh

BENCH_ARGS  ?=
HARNESS_ARGS ?=
DOCS_ARGS   ?=
FMT_ARGS    ?=
LINKS_ARGS  ?=
CORPUS_ARGS ?=
SPIKE_ARGS  ?=
PKG         ?=
NEWPACKAGE_ARGS ?=

.DEFAULT_GOAL := help
.PHONY: help build check test docs fmt-check links corpus editors examples new-package \
	harness harness-check bench fixtures spike all clean

help:
	@echo "quasi — common tasks (wrappers over the existing scripts):"
	@echo ""
	@echo "  make build         cargo build --workspace"
	@echo "  make check         cargo check --workspace --all-targets"
	@echo "  make test          cargo test --workspace (unit + doc tests)"
	@echo "  make docs          docs-as-data gate (scripts/check-docs-as-data.sh)"
	@echo "  make fmt-check     source formatting gate (scripts/check-format.sh)"
	@echo "  make links         markdown cross-link gate (scripts/check-links.sh)"
	@echo "  make corpus        Layer-S corpus gate (scripts/check-corpus.sh)"
	@echo "  make editors       editor-asset gate (scripts/check-editors.sh = npm test)"
	@echo "  make examples      examples/ gate (examples/check-examples.sh)"
	@echo "  make new-package   scaffold a package (set PKG=name, e.g. PKG=my-service)"
	@echo "  make harness       syntax-eval harness (harness/run.sh)"
	@echo "  make bench         check+test benchmark (bench/run.sh)"
	@echo "  make fixtures      regenerate fixtures/monorepo (idempotent)"
	@echo "  make spike         incremental-reproof spike (spikes/reproof/run.sh)"
	@echo "  make all           check test docs fmt-check links corpus editors examples harness bench"
	@echo "  make clean         cargo clean"
	@echo ""
	@echo "Pass-through: BENCH_ARGS / HARNESS_ARGS / DOCS_ARGS / FMT_ARGS"
	@echo "              LINKS_ARGS / CORPUS_ARGS / SPIKE_ARGS / PKG / NEWPACKAGE_ARGS"

build:
	cargo build --workspace

check:
	cargo check --workspace --all-targets

test:
	cargo test --workspace

docs:
	sh scripts/check-docs-as-data.sh $(DOCS_ARGS)

# Source-formatting gate per .editorconfig rules; built-in quasi defaults
# apply when .editorconfig is absent. Errors fail; warnings are advisory.
fmt-check:
	sh scripts/check-format.sh $(FMT_ARGS)

# Markdown cross-link gate (docs/, guides/, repo-root *.md): link targets,
# reference-style definitions, and #fragments. Warnings are advisory.
links:
	sh scripts/check-links.sh $(LINKS_ARGS)

# Layer-S benchmark corpus gate (corpus/layer-s + MANIFEST.md): naming,
# numbering, contract headers, manifest consistency, >= 30 size floor.
corpus:
	sh scripts/check-corpus.sh $(CORPUS_ARGS)

# Editor-asset gate — the same check `npm test` runs (root package.json
# scripts.test wraps this script); wrapped directly so make needs no npm.
editors:
	sh scripts/check-editors.sh

# Examples gate — Layer S parse + canonical names + README quickstart parity
# for examples/ (documented in examples/README.md and docs/08-roadmap.md).
examples:
	sh examples/check-examples.sh

# Package scaffold generator (not a gate): PKG=<name> selects the package,
# e.g. `make new-package PKG=my-service`. Other new-package.sh options go
# through NEWPACKAGE_ARGS. No PKG → script usage error (exit 2).
new-package:
	sh scripts/new-package.sh $(PKG) $(NEWPACKAGE_ARGS)

harness:
	sh harness/run.sh $(HARNESS_ARGS)

# Validate harness inputs and print planned decisions; write nothing.
harness-check:
	sh harness/run.sh --check

bench:
	sh bench/run.sh $(BENCH_ARGS)

fixtures:
	sh fixtures/generate.sh

# The spike gate may be absent in a fresh/partial checkout; degrade
# gracefully instead of failing the wrapper.
spike:
	@if [ -x spikes/reproof/run.sh ] || [ -f spikes/reproof/run.sh ]; then \
		sh spikes/reproof/run.sh $(SPIKE_ARGS); \
	else \
		echo "spike: spikes/reproof/run.sh not present yet — skipping (wave-2/3 lane)"; \
	fi

all: check test docs fmt-check links corpus editors examples harness bench

clean:
	cargo clean
