---
title: Publishing
---

# Publishing

## Once

1. Sign in to [crates.io](https://crates.io) with GitHub and verify your email.
2. Create an API token with `publish-new` and `publish-update`.
3. Check that `repository` in `Cargo.toml` matches your GitHub repository.

## Publish everything

```bash
cargo login
bash scripts/publish.sh
```

On Windows, use Git Bash. Crates are uploaded in dependency order, and versions already published are skipped.

crates.io accepts 5 new crates at once, then 1 every 10 minutes, so the first release takes about 30 minutes. Run it again if it stops.

## Publish by tag

Add `CARGO_REGISTRY_TOKEN` under Settings → Secrets and variables → Actions, then:

```bash
git tag v0.1.0
git push origin v0.1.0
```

## Next versions

Raise the version in both `[workspace.package]` and `[workspace.dependencies]`. Published versions cannot be overwritten or deleted.

## Docs site

Set Settings → Pages → Source to **GitHub Actions**. Changes under `website/` on `main` are deployed.
