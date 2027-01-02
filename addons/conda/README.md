# `tlc-rs` Conda Distribution (`rattler-build` v1)

This directory contains zero-dependency scripts to package `tlc-rs` for Conda ecosystems (`conda`, `mamba`, `micromamba`, `pixi`).
It reuses the five prebuilt GitHub Release binaries to protect GitHub Actions quota.

## 1. Files

| File | Purpose |
| :--- | :--- |
| `render-recipe.py` | Generates `binary/recipe.yaml` and `conda-forge/recipe.yaml` from `SHA256SUMS.txt`. |
| `build-channel.sh` | Builds `.conda` packages and `repodata.json` using `rattler-build`. |

## 2. Supported Conda Platforms

| Conda Subdir | GitHub Release Asset |
| :--- | :--- |
| `osx-arm64` | `tlc-rs-<TAG>-aarch64-apple-darwin.tar.gz` |
| `osx-64` | `tlc-rs-<TAG>-x86_64-apple-darwin.tar.gz` |
| `linux-64` | `tlc-rs-<TAG>-x86_64-unknown-linux-gnu.tar.gz` |
| `linux-aarch64` | `tlc-rs-<TAG>-aarch64-unknown-linux-gnu.tar.gz` |
| `win-64` | `tlc-rs-<TAG>-x86_64-pc-windows-msvc.zip` |

## 3. Render Recipes from `SHA256SUMS.txt`

1. Download `SHA256SUMS.txt` from the GitHub Release page for `<TAG>`.
2. Run the recipe renderer:
   ```sh
   python3 addons/conda/render-recipe.py \
     --tag v0.10.1 \
     --sums SHA256SUMS.txt \
     --out-dir target/conda-recipes
   ```
3. Pass `--source-sha256 <SHA256>` when rendering `conda-forge/recipe.yaml` for submission.
4. Pass `--dist-dir <DIR>` when building from local release archives.

## 4. Build a Local or Static Conda Channel

1. Install `rattler-build` (`>= 0.30`).
2. Run the channel builder:
   ```sh
   addons/conda/build-channel.sh \
     --tag v0.10.1 \
     --sums SHA256SUMS.txt \
     --out-channel target/conda-channel
   ```
3. Pass `--platforms osx-arm64` to build a single target platform.
4. Host `target/conda-channel` on GitHub Pages or `prefix.dev` for static installation.

## 5. Install from a Local or Static Channel

```sh
# conda / mamba / micromamba
conda install --override-channels -c file:///path/to/conda-channel tlc-rs
mamba install --override-channels -c https://example.org/conda-channel tlc-rs

# pixi
pixi add --channel https://example.org/conda-channel tlc-rs
```

## 6. Submit to `conda-forge` (`0` Owner CI Minutes)

1. Compute the SHA-256 of the GitHub tag source tarball (`refs/tags/<TAG>.tar.gz`).
2. Render `conda-forge/recipe.yaml` with `--source-sha256 <SHA256>`.
3. Fork `conda-forge/staged-recipes` and copy `conda-forge/recipe.yaml` to `recipes/tlc-rs/recipe.yaml`.
4. Open a Pull Request on `conda-forge/staged-recipes`.
5. `conda-forge` builds and hosts all packages on its own infrastructure after approval.
