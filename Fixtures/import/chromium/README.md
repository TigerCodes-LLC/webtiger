# Chromium import fixtures

`full/` is a Chromium browser's data folder, cut down to what `webtiger import chrome`, `edge` and `brave` read, and **written by hand**. Nothing in it came from a real browser: every name, address and title is made up, and every host is under `example.com`, `example.org` or `example.net`. It has two profiles in the browser's list, in its order: `Default`, with a bookmark in its bar, a folder holding one bookmark and one of the browser's own pages, and one of the other bookmarks; and `Profile 1`, with one in its bar and one of the mobile bookmarks (`docs/features/098-importing-from-chromium-browsers.md` §3).

`full.expected.json` is what `webtiger import chrome` must write for it. To accept a deliberate change, run the command line's tests with `WEBTIGER_UPDATE_FIXTURES=1` and review the diff.

The importer's own tests (`Core/crates/wt-import/src/chromium.rs`) write the folders they need as they run.
