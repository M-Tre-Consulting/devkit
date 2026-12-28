# Patched dependencies

## i-slint-core 1.19.1

The runtime of [Slint](https://slint.dev), from crates.io, with a change to `items/flickable.rs`. Copyright SixtyFPS GmbH. As source code in this repository it is available under the GNU General Public License, version 3; see [`LICENSES`](i-slint-core/LICENSES). The app uses it under the Slint Royalty-free License, like the rest of Slint.

A page that scrolls vertically and contains rows that scroll sideways did not work well with touch:

- The page held back each press for 100 ms, so a row never saw quick swipes.
- The page took over as soon as the finger had moved 8 px vertically, in any direction and even if the row was already moving.
- Touching a page to stop it also clicked what was below the finger.

With the change, a row gets the press immediately, the first 8 px decide once which of the two scrolls, and a touch that stops moving content does nothing else. The changes are marked with `DevKit patch`, and [`flickable.patch`](flickable.patch) has all of them. `crates/ui/tests/nested_scroll.rs` tests them.

Files that the build does not need were left out: `tests`, `Cargo.lock` and `Cargo.toml.orig`.

### Updating Slint

1. Replace `i-slint-core` with the new version from crates.io, without the files above and their `[[test]]` entries in `Cargo.toml`.
2. Apply the patch: `patch -p1 -d vendor/i-slint-core < vendor/flickable.patch`.
3. Set the new version in `crates/ui/Cargo.toml` and run `cargo test -p devkit-ui`.

If the tests pass without the patch, Slint has fixed this and the whole folder can go, with the `[patch.crates-io]` section in the main `Cargo.toml`.
