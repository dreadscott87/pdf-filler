# PDF Filler

A small desktop app for filling in PDF forms, ticking boxes and adding your
signature. Open a PDF, fill it in, save a copy. Nothing is uploaded; the whole
thing runs on your own machine.

Built with [Tauri 2](https://tauri.app) (Rust) and a plain HTML/CSS/JavaScript
front end. It uses [pdf.js](https://mozilla.github.io/pdf.js/) to show the pages
and [pdf-lib](https://pdf-lib.js.org/) to write your changes back into the PDF.

## Features

- **Fillable forms** — PDFs with built-in form fields get highlighted boxes you
  can type straight into. Text fields, checkboxes, radio buttons and dropdowns
  are all written back into the form.
- **Flat forms** — for PDFs with no form fields, checkboxes are detected
  automatically from the page. Click a box to tick it, click again to clear it,
  and double-click an empty space to type text there.
- **Tick and cross stamps** — stamp a ✓ (shortcut **C**) or a ✕ (shortcut **X**)
  anywhere on the page.
- **Signatures** — draw your signature with a mouse, trackpad or finger, or
  upload an image instead. Place it on the page, drag it to move it and drag the
  corner to resize it.
- **Edit what you add** — drag anything you've added to move it, double-click
  text to change it, and use × (or Delete) to remove it.
- **Zoom** in and out to work on small print.
- **Open by button or drag and drop**, and save through the normal system save
  dialog. Your original file is left alone.

## Keyboard shortcuts

| Key | Action |
| --- | --- |
| **C** | Tick tool on/off |
| **X** | Cross tool on/off |
| **S** | Open the signature pad |
| **Esc** | Put the current tool down |
| **Delete / Backspace** | Remove the selected item |

## Build and run

You'll need:

- [Node.js](https://nodejs.org) 18 or newer
- [Rust](https://www.rust-lang.org/tools/install) (stable)
- The [Tauri 2 system requirements](https://tauri.app/start/prerequisites/) for
  your OS (on macOS that's the Xcode Command Line Tools)

Then, from this folder:

```bash
npm install          # gets the Tauri command-line tool
npm run tauri dev    # run the app while you work on it
npm run tauri build  # build an installable app for your OS
```

The built app ends up under `src-tauri/target/release/bundle/`.

## Project layout

```
src/
  index.html          the whole front end: UI, form filling, checkbox
                      detection, signatures and saving
  vendor/             pdf.js and pdf-lib (Apache-2.0), bundled so the app
                      works offline
src-tauri/
  src/lib.rs          native open and save dialogs
  tauri.conf.json     app name, window size and bundle settings
```

## Licence

MIT — see [LICENSE](LICENSE). pdf.js and pdf-lib in `src/vendor/` are under the
Apache License 2.0.
