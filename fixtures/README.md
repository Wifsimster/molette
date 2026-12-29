# Molette fixture corpus

This directory is the repository-level home for reviewed, sanitized
captures. One physical specimen owns one
directory:

```text
fixtures/devices/<synthetic-specimen-id>/
  manifest.json
  profile.json
  cases/
    <operation>.json
```

Only privacy-verified fixture assets belong here. Never commit native recorder
output, host paths, original hardware identities, passkeys, or unsanitized
temporary files.

## Automatic verification

`cargo test --workspace` discovers every specimen and replays it. Missing files,
extra files, symlinks, invalid identities, and an absent or empty corpus fail the
suite.
