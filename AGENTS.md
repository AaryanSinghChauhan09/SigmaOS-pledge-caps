# AGENTS — SigmaOS-pledge-caps

Automated agents working on this component must:
- Preserve `#![forbid(unsafe_code)]` on all Rust files.
- Keep `Pledge::freeze()` as the irreversible gate — never add "unfreeze".
- Run `cargo test --offline` before every commit.
- Use `SIGMA_BUILD_BIN` env var for build tooling references.
- Document every `Cap` variant in `README.md`.

## Repository Skill

- Read `.agents/skills/sigmaos-pledge-caps-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
