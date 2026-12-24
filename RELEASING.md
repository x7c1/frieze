# Releasing

How a frieze release is versioned, published to crates.io, and checked
afterwards. A release PR sets the version; merging it makes CI publish
the crates, tag the release and publish the GitHub Release.

## Version policy: one version, released in lockstep

Every crate under `crates/` shares the single version declared under
`[workspace.package]` in the root `Cargo.toml`, and **every release
ships all nine crates together at that version**. This is not just a
convention — the CLI depends on it:

- `cargo-frieze` generates a scratch crate that pins
  `frieze = "=X.Y.Z"` and `frieze-usecase = "=X.Y.Z"`, where `X.Y.Z`
  is the CLI's own version. A `frieze` release without the matching
  `frieze-cli` (or vice versa) would leave that pin unresolvable.
- The collector rejects a target crate whose declared `frieze`
  version requirement cannot match that exact pin (see
  [Version skew](#what-the-version-skew-check-means-for-users)
  below), so mixed versions fail fast instead of silently collecting
  zero schemas.

Never publish a subset of the crates or bump a single crate's version
independently.

## The publishable set

All nine crates are published: `cargo install frieze-cli` must be able
to build the binary from crates.io alone, which pulls in the whole
internal graph, and the generated scratch crate additionally resolves
`frieze` / `frieze-usecase` as direct dependencies.

In dependency order (later crates depend on earlier ones):

| # | Crate | Depends on (internal) |
|---|----------------|--------------------------------------------|
| 1 | frieze-model | — |
| 2 | frieze-openapi | — |
| 3 | frieze-macros | — |
| 4 | frieze | frieze-model, frieze-macros |
| 5 | frieze-usecase | frieze-model, frieze-openapi |
| 6 | frieze-fs | frieze-model, frieze-openapi, frieze-usecase |
| 7 | frieze-cargo | frieze-model, frieze-openapi, frieze-usecase |
| 8 | frieze-wire | frieze-fs, frieze-cargo, frieze-usecase |
| 9 | frieze-cli | frieze-model, frieze-usecase, frieze-wire |

Internal dev-dependencies are declared as version-less path
dependencies, so `cargo publish` strips them and they play no role in
the release order.

## Cutting a release

Releases go through the release PR flow of
[colophon](https://github.com/x7c1/colophon)'s reusable workflows, with
its `semver` scheme.

### The release PR

1. **It opens and refreshes itself.** Every push to `main`
   (`.github/workflows/release-pr.yml`) opens, or refreshes, one PR
   titled `Release vX.Y.Z`, labelled `release`, on a branch named
   `release/...`. The branch is `main` plus one commit that sets the
   new version; [`scripts/set-workspace-version.sh`](scripts/set-workspace-version.sh)
   writes it into both places of the root `Cargo.toml`
   (`[workspace.package] version` and the internal entries of
   `[workspace.dependencies]`) and into `Cargo.lock`. The PR is opened
   as a draft: an open release PR does not mean anyone has decided to
   release. While it is a draft, CI skips its jobs (`all-green` passes
   on the skips) and the `validate / release-pr` check passes without
   judging it. A manual run of the Release PR workflow opens it without
   waiting for the next push.
2. **Choose the version.** The PR proposes the patch after the last
   tag. To release a minor or major instead, edit the PR title
   (`Release v0.1.3` → `Release v0.2.0`, or → `Release v1.0.0`); the
   refresh that follows rewrites the version commit, and later
   refreshes keep the title.
3. **Write the summary** in the PR body, above the
   `<!-- changelog:auto -->` marker, and delete the
   `<!-- release-summary:todo -->` comment. The summary becomes the
   body of the GitHub Release; the changelog below the marker is
   regenerated on every refresh. A release announcement should remind
   users to update the CLI and the library dependency together (see
   [Version skew](#what-the-version-skew-check-means-for-users)).
4. **Mark it ready for review** once you decide to release. That runs
   CI and `validate / release-pr` (title and summary) on it. Any
   refresh — a push to `main`, a title edit, a manual run — turns it
   back into a draft, since what you decided on has changed: review the
   new content and mark it ready again.
5. **Squash-merge it.** The CI run of the merge commit does the rest.

### What merging does

In the CI run of the merge commit on `main`, once `all-green` has
passed, the `release` job of `.github/workflows/ci.yml` calls
`.github/workflows/release.yml`, whose jobs run in this order:

1. `plan` recognises the merged release PR and reads the version from
   its title. On any other commit the release ends here.
2. `verify` packages and builds all nine crates with
   `cargo publish --dry-run --workspace`.
3. `crates` publishes them to crates.io in dependency order, with a
   short-lived token from
   [Trusted Publishing](https://crates.io/docs/trusted-publishing).
4. `publish` tags the commit `vX.Y.Z` and publishes the GitHub Release
   with the summary. The Release carries no assets.

When one of these fails, the CI run turns red, though its `all-green`
stays green. After merging, check that the run finished; then do the
[post-publish verification](#post-publish-verification).

### When a release fails

**Re-run the failed jobs** of that CI run if the cause was outside the
commit: a network failure, a setting, a missing summary (write it in the
merged release PR first). Crates already on crates.io are skipped.

**If the fix needs a new commit**, a re-run cannot pick it up. As long
as `publish` has not run, nothing is tagged. Merge the fix, which
opens a new release PR, and look on crates.io for crates that already
have the failed version:

- **None has it:** release the same version again. The PR proposes the
  patch after the last tag, so edit the title if the failed version was
  a minor or major.
- **Some have it:** do not release that version again. A published
  version cannot be replaced, so the nine crates would come from
  different commits. Edit the title to the next minor after a failed
  patch, or to the next major after a failed minor. For example, when
  the last tag is `v0.1.0` and `v0.1.1` failed, release `v0.2.0`:
  `validate / release-pr` counts versions from the last tag, so it
  refuses `v0.1.2`.

### Adding a crate

Trusted Publishing cannot create a crate, and a release publishes
nothing while a publishable crate is missing from crates.io. So after
the PR that adds a crate under `crates/` is merged, and before the next
release:

1. Publish its first version by hand from `main`, at the version the
   workspace has then, with a crates.io token of your own:

   ```console
   cargo publish -p <crate>
   ```

   This builds against the internal crates on crates.io. If the new
   crate needs changes to them that are not released yet, add
   `--no-verify`; the next release publishes a set that matches.

   crates.io limits new crate names: by default five in a row, then one
   every ten minutes.
2. Register its Trusted Publisher (see
   [Repository setup](#repository-setup)).

If a release has already failed because the crate was missing, `main`
carries the new version, and step 1 fails there: the internal crates it
depends on are not on crates.io at that version yet. Run step 1 from the
commit before the merged release PR instead, do step 2, then re-run the
failed jobs.

Add the crate to [the publishable set](#the-publishable-set) in the PR
that introduces it.

### Setting the version by hand

The version is never edited by hand for a release: the release PR's
commit sets it. To see what that commit does, or to set a version
locally, run the same script from the repository root:

```console
scripts/set-workspace-version.sh X.Y.Z
```

It rewrites `[workspace.package] version` and the `version` of every
internal entry under `[workspace.dependencies]`, brings `Cargo.lock` in
line, and fails unless `cargo metadata` then reads that version for
every published crate. Its header says why nothing else (the fixture
packages, the example) follows a release.
`scripts/tests/set-workspace-version.test.sh` tests it against
throwaway copies of the workspace.

### Repository setup

The flow relies on these settings of the repository:

- **A GitHub App** that opens and refreshes the release PR, so that CI
  and the validate check run on its pushes (pushes made with a
  workflow's own token start no workflows). Its client ID is the
  repository variable `RELEASE_APP_CLIENT_ID`, its private key the
  secret `RELEASE_APP_PRIVATE_KEY`.
- **Squash merge.** `release.yml` recognises a release by the squash
  commit of the merged release PR on `main`.
- **The environment `crates-io`**, which the `crates` job runs in. Its
  deployment branches are limited to `main`. crates.io does not check
  the branch, so this limit is what stops a run on another branch from
  publishing.
- **A Trusted Publisher on crates.io for every crate**, in the crate's
  settings, with these values:

  | Field | Value |
  |---|---|
  | Repository owner | `x7c1` |
  | Repository name | `frieze` |
  | Workflow filename | `ci.yml` |
  | Environment | `crates-io` |

  The workflow is the one that starts the run, not `release.yml`.
  Renaming `ci.yml` breaks publishing until every crate is updated.
- **Required checks on `main`:** `all-green` (CI), and
  `validate / release-pr`, which holds the release PR to its title and
  summary rules once it is ready for review and passes on every other
  PR. `validate / release-pr` is added to the `main` ruleset by hand
  once the workflow exists on `main`.

## Post-publish verification

From a scratch directory **outside** this repository, so nothing
resolves against the checkout:

1. Install the CLI from crates.io:

   ```console
   cargo install frieze-cli --locked
   ```

2. Create a minimal package that depends on the released `frieze`
   (one `#[derive(Schema)]` type, one partial document, one
   `[[package.metadata.frieze.outputs]]` entry — the from-zero
   walk-through in [`docs/cli/README.md`](docs/cli/README.md) is exactly this) and
   run:

   ```console
   cargo frieze generate
   cargo frieze generate --check
   ```

   The first run must write the declared output; the second must
   report it `up-to-date` and exit 0.

## What the version-skew check means for users

The scratch crate's `=X.Y.Z` pin means a user's crate and their
installed `cargo-frieze` must agree on the frieze version:

- If the crate's declared requirement (e.g. `frieze = "0.2"`) cannot
  match the installed CLI's version (e.g. `0.1.0`), the run fails
  before any build with an error naming both versions. The fix is to
  upgrade whichever side is behind: bump the `frieze` dependency, or
  `cargo install frieze-cli --version <matching>`.
- A crate that declares `frieze` as a **path dependency** into a
  checkout of this repository is exempt from the version check: the
  scratch crate mirrors the same path (and takes `frieze-usecase`
  from the same checkout), so both sides resolve one instance by
  construction. This is the local-development route — it assumes the
  `cargo-frieze` in use is built from that same checkout.

So a release announcement should remind users to update the CLI and
the library dependency together — after an upgrade of one side only,
the first `cargo frieze generate` (or `--check` in CI) fails with the
version-skew error rather than misbehaving quietly.
