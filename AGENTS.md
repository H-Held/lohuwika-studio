# Rules for AI agents working in this repository

Binding for every AI tool. [docs/WORKFLOW.md](docs/WORKFLOW.md) holds the rules
shared by all four repositories: style, branches, locks, parallel work, progress,
merge, decisions, tests, protected files. Read it completely before changing
anything. This file holds only what is special here.

| When | Read |
|---|---|
| Take a ticket | [tickets/BOARD.md](tickets/BOARD.md) **on `dev`**, then `rd.md` and `eval.md` of the ticket |
| Create, move or archive a ticket | [tickets/README.md](tickets/README.md) |
| Run or write tests | [docs/TESTING.md](docs/TESTING.md) |
| Scope, order or boundaries of a part | [docs/PRODUCT_PLAN.md](docs/PRODUCT_PLAN.md) |
| Background | [README.md](README.md), [docs/PLAN.md](docs/PLAN.md) |
| Work on the interface to LoHuWiKa or KiCad | in the LoHuWiKa repository: `AGENTS.md`, `docs/VERSIONING.md`, `docs/integration/KICAD_FORK.md` |

## Hard limits

Details: WORKFLOW.md.

- **Lock first, then work.** Lock = `tickets/NNN-slug/LOCK.md` on `dev`.
- **`main` and tags:** only Henry, or his AI on his explicit order.
- **Never** force-push or delete a permanent branch (`main`, `dev`).
- **Protected files** (this file too): change only with Henry's order or a closed
  decision.
- **Never manipulate tests.** Never loosen a tolerance or limit to make a test
  pass. If one looks wrong, open a decision.
- **No secrets, private data, e-mail addresses or local user paths** in files.

## Every change

- Rust: `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked --
  -D warnings` and `cargo deny check` must pass before every commit, and the tests
  that WORKFLOW.md, "When to run what", asks for. All tests:
  `scripts/full-test.sh` (docs/TESTING.md, "Full run"). No `unsafe` without a comment explaining why it
  is sound.
- Dependencies only under MIT, Apache-2.0, BSD, ISC, Zlib, Unicode or MPL-2.0
  (unmodified); never GPL/LGPL/AGPL. Other licences: one exception per package
  in `deny.toml`, only with Henry's decision.
- Keep logic out of widgets so it can be tested without a window. Positive and
  negative tests for every feature.
- Never duplicate engine or validator logic; call LoHuWiKa crates or its API.
- Never link Studio code with KiCad. lohuwika-eda starts Studio as a separate
  program.
- English, commits `area: summary` (areas: core, app, docs, ci, repo, tickets),
  signed off with `git commit -s`.
- Add an entry with version impact to CHANGELOG.md.
