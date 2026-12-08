# Archon integration: development milestone

This is not a production release. Archon remains a separate repository, pinned
at `vendor/archon`; `integrations/archon/source-revision` records the commit.
The initial pin is local and must be published to the Archon remote before CI
or fresh remote clones can fetch it. No push has been performed.

## Image and service

The Fedora 44 archon-builder stage builds the locked release CLI and the
separate Rust service. Artifacts join the existing files stage. Rust development
tools stay in the builder. Final image checks execute the CLI and inspect
service library linkage. Fedora's build toolchain follows its package repository;
the toolchain/base image is not yet digest-pinned, so bit-for-bit reproducibility
is not claimed. Runtime library and image-size verification require an image build.

The service is org.arka.Archon1 at /org/arka/Archon1, started by systemd as a
dynamic unprivileged user. It has a read-only filesystem, no capabilities,
no network address families except UNIX, private devices/tmp, and memory/task
limits. It does not execute bootc. Status comes from ArkaOS's existing publisher,
with its 12-minute freshness check and v1 schema validation. RPM inventory uses
a fixed executable/argv, a 15-second deadline and a 4 MiB output bound.

D-Bus contract:

| Method | Result / scope |
| --- | --- |
| GetCapabilities | array of (operation, availability) strings |
| GetSystemStatus | (image, version, reboot required, rollback available) |
| ListInstalled | array of (RPM name, EVR, architecture) |
| SearchPackages(query) | installed RPM matches only, maximum 200 |
| GetPackageInfo(name) | installed RPM records with exact name |
| CreatePlan, ValidatePlan, ApplyPlan, GetTransaction | explicit NotSupported |

Search does not discover available Fedora repository packages. No install
button should infer installability from an inventory result. The API is a
versioned development contract, not a stable production ABI. Capsule adds an
asynchronous GIO client for live image status; existing Flatpak code is preserved.
It displays backend failures rather than fabricated status.

## Image plans and trust

Archon's shared image module defines proposal serialization, digest/source and
expiry validation, bounded canonical package lists, and legal transaction state
transitions. It does not generate resolved plans or execute transactions.
Dependency resolution, approved-source policy, controlled rootless builders,
provenance verification, replay-resistant durable records, polkit-authorized
staging and post-boot health correlation remain unimplemented. No root mutation
service or polkit permission is shipped. Existing signing CI and update/rollback
paths are unchanged. Build/stage exit codes must never imply boot success.

## Development and checks

Initialize: `git submodule update --init vendor/archon`.
Update: check out a tested published commit inside vendor/archon, update
source-revision, and commit the gitlink and revision file together. Develop
Archon in ~/archon, independent of the OS checkout.

Executed:

- `cargo test --offline --locked -p archon-distro`: 34 passed.
- `cargo build --offline --locked --release -p archon-cli --bin archon`: passed.
- CLI --help, ArkaOS capabilities, and install --dry-run rejection: verified.
- `cargo test --offline --locked --workspace`: failed in five existing AUR
  tests because the sandbox prohibits their local socket listeners.
- `cargo test --offline --locked -p archon-cli --bin archon`: 37 passed.
- Published-status parser tested in an isolated Cargo harness: 9 passed.
- Service cargo test: blocked by crates.io DNS and missing cached zbus.
- Capsule cargo check: blocked by missing cached gtk4.

The service lockfile was derived from the existing arkad lockfile dependency
closure; full Cargo resolution/build must validate it before merging. Metadata
parsing alone does not validate the dependency graph. Service startup, D-Bus
introspection, policy tests, Capsule compilation and GUI testing remain required.
The new CI contract job has not run here. No container engine or VM validation
was available. Do not publish this as production-ready.

## Disposable VM acceptance

After publishing the source pin and passing source CI, build with
`podman build -f Containerfile -t localhost/arkaos-archon:test .` and use the
repository's existing disk/VM workflow. In the VM verify `archon --help`,
`archon capabilities`, `systemctl status archon-service`, and
`busctl introspect org.arka.Archon1 /org/arka/Archon1`. Compare inventory to rpm,
check stale/missing publisher errors, and open Capsule's OS Image tab. Exercise
Flatpak and privacy service regression checks. No image-package staging is
available yet. Future deployment tests must use disposable signed test images,
then verify reboot health and rollback without production signing keys.

## Durable journal increment

The service now contains a journal module using the pinned Archon transition
contract. Revisions are exclusive-create, fsynced files in a private directory;
replays, skipped states, invalid identifiers and malformed records fail closed.
It is not connected to D-Bus execution yet and does not certify authorization
or external evidence. Four isolated journal/contract tests passed. The full
service still cannot compile here because zbus is absent and DNS lookup of
index.crates.io fails. No container engine or QEMU is installed. Resolved plans,
image construction, signature verification, staging and boot validation remain
unimplemented; this journal is not a substitute for those operations.

## Contribution boundaries

Follow CONTRIBUTING.md's Archon workflow. The source-pin check verifies that
the pinned Archon commit leaves existing native backend implementation files
unchanged. Its optional --base check flags OS firmware, kernel, privacy, trust
configuration and existing boot-status/greenboot changes for separate review.
This is a diff-scope check, not a runtime compatibility guarantee. Current
integration passed against ArkaOS base ca298ca. Firmware and existing native
backend implementation files have no changes in this contribution. The
Containerfile and Capsule still require complete image/VM regression testing.
