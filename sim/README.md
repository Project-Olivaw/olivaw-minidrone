# mini-sim

The model the Olivaw Minidrone's flight controller was designed on: a rigid body built from
`hardware/params.toml`, the gain design, the code generator for the firmware constants, the
golden fixtures, and the firmware core running in the loop.

Reverse engineered, designed and simulated. Not built yet. Every mass, thrust and time constant
in the model is an estimate until it is measured on the kit: the gains are a starting point.

```sh
uv sync
uv run mini design        # gains and stability margins
uv run mini codegen       # firmware/mini-params/src/lib.rs, app/src/drone/params.generated.ts
uv run mini fixtures      # fixtures/*.json
uv run mini check         # fails if a generated file is stale
uv run mini sim hover     # scenarios: see `uv run mini sim --help`
uv run pytest && uv run ruff check .
```

`docs/11-tuning.md` says how to replace the guesses with measurements.
