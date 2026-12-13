# Agent capabilities (discovery, F0)

Date: 2026-12-12. Repository: `akunaiku2-ux/2RustTDSikikAAAA` (public, MIT).

Each row was exercised, not assumed. Evidence is a real call result.

| Capability | Available | Evidence / notes |
| --- | --- | --- |
| Read repo contents / git history | yes | `git log`, `gh api repos/.../contents/...` |
| Commit and push to the session branch | yes | commit `c5efa92` pushed to `arena/4b26ca9c-2rusttdsikikaaaa` |
| Create branches locally | yes (git) | Not used: Arena session is pinned to one branch |
| Open a pull request | yes (token has `pull`/`push`/`admin` on the repo) | Not exercised yet in F0 |
| Merge a pull request | yes (admin) | Not exercised yet in F0 |
| Issues / labels / milestones | yes | label `f0` created; milestone `M1` created (id 1) |
| Trigger workflows (push, `workflow_dispatch`) | yes | run `49007946692` (`capability-probe`) success |
| Read run status / job step conclusions | yes | `gh api .../actions/runs/<id>/jobs` |
| Read raw job logs | **no** | `results-receiver.actions.githubusercontent.com` is outside the sandbox allowlist (connection EOF) |
| Download run artifacts | **no** | artifact download redirects to `objects.githubusercontent.com`, also blocked |
| Create a release / upload assets | yes (`contents: write`) | `release.yml` implements it; not exercised yet in F0 |
| Edit `.github/workflows/**` | yes | push of workflow files accepted (probe workflow ran) |
| Read other public repos | yes | cloned `tgdrive/teldrive` at `49b58a66829fd987433ce75fb72fa471612b8278` |
| Reach `crates.io` / `docs.rs` | **no** | blocked; crate versions are verified through GitHub release/tag APIs instead |
| Local Rust / JDK / Gradle toolchain | **no** | not installed in the sandbox and upstream hosts are blocked; all builds run in GitHub Actions |

## Consequences and adaptations

1. **No local compile loop.** Every change is validated by CI. Work is batched and
   each push is treated as a verification round (INTI 2.1).
2. **Raw logs are invisible.** CI jobs tee their important command output into
   `ci-logs/` and upload it as an artifact; the `report` job concatenates those
   tails into `reports/<run_id>.md` and commits it to the session branch so the
   agent can read it through `api.github.com`. This replaces the `ci-feedback`
   branch from INTI G2.4, because the Arena session is pinned to one branch.
3. **Dependency versions** are pinned to versions verified through
   `api.github.com` release/tag listings (see `docs/TOOLCHAIN.md`).
