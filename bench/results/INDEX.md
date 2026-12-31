# Bench index — check+test wall-clock on the dogfood fixture

Rebuilt by bench/run.sh on every timed run. Medians are per-sample
combined check+test wall-clock (ms); the verdict column compares each
run's edit median against that run's own recorded gate (default 1000 ms).
Raw samples per run: `results/<tag>.tsv`.

| Tag | Mode | Samples | full combined med | edit combined med | Verdict |
|-----|------|---------|-------------------|-------------------|---------|
| 20261231T131904Z | scaffold | 3 | 12 | 12 | PASS (1000 ms) |
| phase0-baseline | scaffold | 3 | 13 | 12 | PASS (1000 ms) |
