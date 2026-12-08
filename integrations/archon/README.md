# Archon source integration

`vendor/archon` is an independent Git submodule. Initialize with
`git submodule update --init vendor/archon`. Update only to a reviewed, tested
commit; commit the gitlink update with the integration changes. The local
sibling checkout is the development source, not a runtime dependency.

The service is deliberately unprivileged. No polkit actions grant mutations
until an image builder and deployment broker are implemented and validated.
