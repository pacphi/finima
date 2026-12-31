# Finima

A private, self-hosted personal finance app. It imports bank files, sorts transactions with a local AI model and shows
budgets, goals and trends. The backend is Rust (Axum, PostgreSQL), and the frontend is React and TypeScript.

## Read first

| For                          | Read                                   |
| ---------------------------- | -------------------------------------- |
| Setup                        | `docs/guides/quick-start.md`           |
| How the parts fit            | `docs/guides/architecture-overview.md` |
| Commands, tests and releases | `docs/guides/maintainer-guide.md`      |
| Decisions                    | `docs/ADRs/`                           |

## Commands

```bash
make docker-infra       # local database and storage, needs Docker
make dev                # backend on port 3000, frontend on port 5173
make test               # unit tests, no database needed
make test-integration   # backend tests with a test database
make ci                 # format, lint, types and unit tests
make audit              # known security problems
```

Run `make ci` before a pull request, and `make test-integration` too if you changed the backend.

## Money and privacy

- **Never commit real bank data**: no statements, exports, account numbers, balances or screenshots of them. This repo
  is public. Use `data/sample/` or made-up data in tests and examples.
- Never read or upload a person's real bank files without asking.
- Data stays on the user's machine. Don't add a cloud call or tracking. A change to that needs its own decision record.
- Never log transactions, tokens or sign-in links. Never commit `.env`.
- Use exact decimal types for money, never floating point, and test the rounding and the sign.

## Rules

- Backend code is in `crates/`, one crate for each job. Database code belongs in `crates/finima-db/`.
- Make a new migration with `make migrate-create name=...`. Never edit one that has been merged.
- Settings live in `config/*.yaml`, not in code.
- The frontend uses pnpm, not npm. Work inside `frontend/`.
- A security exception in `audit-ignore` needs a comment with the reason. Remove it once a fixed version is out.
- Ask before running `make clean-all` (it deletes the local database), `make sample-purge` or `make release` (it tags
  and pushes).

## Changes

Use [Conventional Commits](https://www.conventionalcommits.org/); the changelog is made from them. Work on a branch and
open a pull request against `main`.
