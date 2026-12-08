# Safari import fixtures

Every file here is **made up**: nothing came from a real Safari, every name, address and title is invented, and every host is under `example.com` (`docs/features/104-importing-from-safari.md`).

- `full.xml` is a bookmarks file in the shape Safari keeps one in: its favourites bar with a bookmark, a folder in it and a bookmarklet; its Bookmarks Menu; another folder at the top; a bookmark at the top in no folder; its Reading List with one page; and one of Safari's own entries (History). `full/Bookmarks.plist` is that file in Apple's binary form, as Safari keeps it, written by Apple's own tool:

  ```sh
  plutil -convert binary1 -o full/Bookmarks.plist full.xml
  ```

  `full.expected.json` is what `webtiger import safari` must write for it. To accept a deliberate change, run the command line's tests with `WEBTIGER_UPDATE_FIXTURES=1` and review the diff.

- `kinds.xml` holds one of each kind of object the reader of property lists reads (strings in ASCII and in UTF-16, integers of every width, a real, a date, true and false, data, a list of sixteen, and a string used twice); `kinds.plist` is it in the binary form, written the same way (`plutil -convert binary1 -o kinds.plist kinds.xml`).

The binary files were written on macOS 27.2. The importer's own tests (`Core/crates/wt-import/src/safari.rs` and `plist.rs`) also write files in the binary form as they run, for the shapes no file of Apple's has.
