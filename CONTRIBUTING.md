# Contributing to ArkaOS

Thanks for helping. ArkaOS is a developer preview, so the most useful
contributions right now are **testing on real hardware**, bug reports, and small,
focused fixes.

## Reporting bugs

Use the issue form. Tell us whether you ran ArkaOS in a virtual machine or on a
real computer (make and model), the version (`cat /usr/lib/arkaos-release`), and
what you expected to happen. Security problems go through [SECURITY.md](SECURITY.md),
not public issues.

## Building

The whole OS is one container image. See [docs/BUILDING.md](docs/BUILDING.md).

```sh
podman build -t localhost/arkaos:dev .
scripts/make-disk.sh output/disk.raw 20G   # bootable disk image
```

## Before you open a pull request

1. **Run the source checks** for what you touched, for example
   `cargo test` in `arkad/` or `arka-shell/`, and `python3 scripts/test-oobe-apply.py`.
2. **Boot it.** A change that compiles isn't done: build the image and boot it
   in a VM (see [docs/TESTING.md](docs/TESTING.md)). Say in the pull request what
   you checked.
3. **Check every new sentence a user will read.** ArkaOS only claims what it can
   show. Say what a setting *does*, never that someone "is protected" or "can't
   be tracked". No scores or percentages for privacy.
4. **Keep it small.** One topic per pull request and per commit.

## Commit messages

[Conventional Commits](https://www.conventionalcommits.org/), subject line only:

```
fix(dashboard): show when a check is out of date
feat(arkad): check the firewall zone
docs(readme): describe the Fedora 44 candidate
```

## Design

ArkaOS builds on Fedora bootc, systemd and KDE Plasma instead of replacing them.
Read [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) and
[docs/DECISIONS.md](docs/DECISIONS.md) before proposing larger changes.

## Code of conduct

Everyone taking part follows the [Code of Conduct](CODE_OF_CONDUCT.md).

## Archon integration contributions

Keep this contribution focused on package management. ArkaOS owns image policy,
signing, deployment and recovery; Archon owns package logic in its independent
repository. Preserve existing distro adapters, firmware, kernel configuration,
boot setup and privacy enforcement. Changes to those areas need a separate,
focused contribution and their own validation.

Develop Archon in its sibling checkout. Update `vendor/archon` only to an exact,
reviewed commit and update `integrations/archon/source-revision` alongside it.
The commit must be available from the configured remote before opening the PR.
Do not edit vendored source directly or publish a pin to an uncommitted branch.

Run these checks from the ArkaOS root:

```sh
python3 scripts/check-archon-integration.py --base origin/master
cargo test --locked --manifest-path vendor/archon/Cargo.toml -p archon-distro
cargo test --locked --manifest-path vendor/archon/Cargo.toml -p archon-cli --bin archon
cargo test --locked --manifest-path archon-service/Cargo.toml
cargo check --locked --manifest-path arka-shell/Cargo.toml -p arka-capsule
```

Build and boot the exact image as required above. Verify service startup and
D-Bus errors, package inventory against RPM, Capsule status, existing Flatpak
installation, and privacy service health. Run privileged image operations only
in a disposable VM. Signature, authorization, failure and rollback checks are
required before enabling image mutations. See
[the integration status](docs/ARCHON-INTEGRATION.md) for missing functionality.

Report source checks, image build and VM checks separately in the PR, including
commands, source revisions and failures. An unavailable test is pending, not a
pass. Keep incomplete integration changes on the development branch until the
repository's boot-validation requirement is met.
