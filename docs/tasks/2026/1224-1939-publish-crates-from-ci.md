---
status: completed
pipeline_phase: null
plan: null
base_ref: null
perspectives: [completeness, clarity]
max_refine_rounds: 3
retries_remaining: 1
check_command: 'docker run --rm -v "$PWD:/repo" -w /repo rhysd/actionlint:1.7.12 && bash scripts/tests/set-workspace-version.test.sh && [ "$(grep -rhF "uses: x7c1/colophon/" .github/workflows | grep -cF "@81873e669905f6c336a90b9de65b3ac8863a493d # v0.5.0")" = 5 ] && [ "$(grep -rhF "uses: x7c1/colophon/" .github/workflows | wc -l)" = 5 ] && ! grep -qE "^ +workflow_run:" .github/workflows/release.yml && grep -qE "^ +workflow_call:" .github/workflows/release.yml && grep -qF "needs.all-green.result ==" .github/workflows/ci.yml && grep -qF "environment: crates-io" .github/workflows/release.yml'
assignee: null
branch: task/1224-1939-publish-crates-from-ci
created_at: '2026-12-24T10:39:27Z'
updated_at: '2026-12-24T10:46:58Z'
---

# ci: publish the crates to crates.io from CI when a release PR lands

## Overview

A frieze release is tagged by CI, but a person then publishes the nine crates
to crates.io by hand, with a token of their own. colophon v0.5.0 can publish
them during the release with crates.io's Trusted Publishing. Switch to it.

crates.io refuses a Trusted Publishing token to a run started by
`workflow_run`, so the release has to move from its own `workflow_run` run into
the CI run of the push to main. colophon's guide describes the shape:
https://github.com/x7c1/colophon/blob/v0.5.0/docs/usage.md#publishing-crates

The settings outside the repository are in place: the GitHub environment
`crates-io` exists and admits only `main`, and each of the nine crates has
`x7c1/frieze`, `ci.yml` and `crates-io` registered as its Trusted Publisher.

### Workflows

- `ci.yml`: add a `release` job that calls `./.github/workflows/release.yml`,
  needs `all-green`, and runs only when
  `!cancelled() && needs.all-green.result == 'success'` on a push to `main`.
  `!cancelled()` is required: `validate-title` is skipped in a push run, and
  GitHub would then skip this job too. It grants the union of what release.yml
  needs: `contents: write`, `pull-requests: write`, `id-token: write`. The
  `release` job stays out of the `needs` of `all-green`; adjust the comment
  there. Leave `test`, `validate-title` and the behaviour of `all-green` alone,
  and add no concurrency group.
- The file name `ci.yml` is now what crates.io matches, so a comment has to say
  that renaming it breaks publishing. The comment that calls `name: CI`
  load-bearing is no longer true.
- `release.yml`: trigger on `workflow_call` only. Jobs: `plan` (colophon,
  semver); `verify`, which has no token, checks out the planned commit, installs
  the toolchain the way `ci.yml` does and runs
  `cargo publish --dry-run --workspace`; `crates` (colophon's
  `publish-crates.yml`, environment `crates-io`); `publish` (colophon's
  `release-publish.yml`), after `crates`. Rewrite the header comment.
- Pin all five colophon calls, `release-pr.yml` and `validate-release-pr.yml`
  included, to `81873e669905f6c336a90b9de65b3ac8863a493d # v0.5.0`.

### `RELEASING.md`

Rewrite it for the new flow. Merging the release PR publishes the crates, then
tags, then publishes the GitHub Release; nobody publishes by hand. Remove the
manual publishing steps. Keep the version policy, the publishable set, setting
the version by hand, the post-publish verification and the version-skew
section. It has to cover:

- What merging the release PR does, in order, and that the CI run of the merge
  commit turns red when a release step fails, though `all-green` stays green.
- Recovery: re-run the failed jobs of that run; crates already on crates.io are
  skipped. When the cause needs a new commit instead, nothing is tagged yet: if
  no crate was published the same version can be released again, and if some
  were, release the next version, because a published version cannot be
  replaced and all nine must match.
- Adding a crate: Trusted Publishing cannot create one, and a release publishes
  nothing while a publishable crate is missing from crates.io. Publish its
  first version by hand, at the version the workspace has then, and register
  its Trusted Publisher before the next release. Keep the limit on new crate
  names if it still helps there.
- Repository setup: the environment `crates-io` and why it admits only `main`
  (crates.io does not check the branch), and the Trusted Publisher values of
  every crate.

Update any other text in the repository that the change makes untrue.

Out of scope: releasing a new version, and any change to the crates.

## Acceptance criteria

### Automated (pipeline-verified)

- [x] actionlint passes on every workflow
- [x] All five colophon calls are pinned to v0.5.0 by commit
- [x] `release.yml` is triggered by `workflow_call` and not by `workflow_run`; the `release` job checks the result of `all-green`; `publish-crates.yml` runs in the `crates-io` environment
- [x] The version writer's tests pass

### Before merge (verified outside the check command)

- [x] In a throwaway copy of the workspace set to 0.1.1, the command of the `verify` job (`cargo publish --dry-run --workspace`) builds all nine crates, and none of the fixtures or the example
- [x] `RELEASING.md` tells nobody to publish an existing crate by hand, and every file, job and setting it names exists
