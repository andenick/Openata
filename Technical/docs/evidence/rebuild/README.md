# Studies behind the rebuild plan

Written on 28 December 2026 for [REBUILD.md](../../REBUILD.md). Old names on purpose: they are a record.

| File | What |
|---|---|
| `1_machinery.md` | How one plugin can hold several modes: state, host controls, latency, loading |
| `2_instruments.md`, `2_instruments_map.csv` | 29 instruments: where each control goes, first draft |
| `3_effects_tone_dynamics.md`, `4_effects_space_motion.md` | 41 effects, the same |
| `5_max_names_outside.md` | Max devices, search words, how names look in Live |
| `6_critic_musician.md`, `7_critic_engineer.md` | What two critics found in the first version of the plan |
| `params.json` | Every control of the 70 plugins, read from the source |
| `scripts/check2.py` | Checks `tools.json`. Run it from the root of the repository |

Where a report and `tools.json` disagree, `tools.json` counts. Places called "(temporary folder)" are not kept. The scripts that made `tools.json` are here for reference; they need paths of the time.
