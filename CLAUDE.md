# CLAUDE.md

Dragonfish is the photo library and RAW developer of Hadal. Read `CLAUDE.md` in `AbyssinianSystems/hadal` first: its hard rules (Rust, ports, typed commands, recipes, tokens, licence, REUSE) apply here too.

## What goes where

- Engine ports and adapters live in hadal, also the ones only Dragonfish uses (hadal ADR-001).
- `spikes/` is throwaway code with its own workspace. Its results are in `docs/`.
- Decisions go in `adr/ADR-XXX-short-title.md`, same rules as hadal's `adr/README.md`. A decision about a port or an adapter goes in hadal.
- Never commit a RAW sample file. List its name, source and SHA-256 instead.

## Working here

Dragonfish follows the shared project playbook. Pull requests go to `main` and squash.

- Branch from `main` and use a new branch for every work pull request.
- The pull request title is a conventional commit and the branch a conventional branch (`claude/` is allowed). `scripts/check-conventions` checks both in CI. The title becomes the commit, so write it for users.
- Before pushing: `reuse lint`, and `cargo fmt --check`, `cargo clippy` and the tests for what you changed.
- Nothing enforces the checks here. Read every check yourself and merge only when all are green.
- A pull request that adds or supersedes an ADR opens as a draft and waits for Rihoj, unless Rihoj already made that choice in chat or on a card.
- Never force-push. To resolve a conflict, merge `main` into the branch. Do not stack pull requests.
- Put "Part of #N" in the pull request text.
- Repo settings, tags and anything that publishes need Rihoj's word.
- GPL-3.0-or-later for code, CC-BY-SA-4.0 for docs. No GPL-3.0-only part ships (hadal ADR-042).
