# Changelog

## 2.2.7

- The "Capture date" field now shows and changes the date the photo was taken. Earlier versions showed and wrote the
  photo's modification date instead, so changing or emptying the field left the capture date in the saved copy. Check
  any copy you made that way.
- Dates stay as they are unless you change this field. Emptying it removes the capture date, the digitization date and
  their XMP copies. It keeps the modification date, which can hold the same time; "Clean / remove all metadata" removes
  everything.

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 2.2.6

- The toolbar, the detail panel and the Folder button are hidden while there is nothing to use them on.
- About shows the project's new address: github.com/MrAurevo/PixClean.

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 2.2.5

- The title bar shows the app name and version.
- The author's name is now shown as Mr-Aurevo.
- Updates: release pages are also accepted from the project's new GitHub home, MrAurevo. Install this version so that the
  "Open on GitHub" button of an update notice keeps working after the move; earlier versions refuse the new address.

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 2.2.4

- New app icon.
- The detail panel says it shows the original once a clean copy exists.

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 2.2.3

- **Wrong or half-filled GPS coordinates are now refused with a clear message.** The copy used to be saved without any
  location, and nothing said so.
- When the edited copy no longer has the image's GPS location, the app now says that it was removed.
- A settings file that cannot be read is no longer replaced when you change the language or an option, which erased
  the settings shared with the other Mr-Aurevo-X apps. The "check for updates" box in About says when a choice cannot
  be saved.

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 2.2.2

Security patch release.

- Security: values shown in the interface are escaped before display, as protection against HTML injection.
- Crypto tips: the dialog now works the same way in every app; the Discord and tips buttons no longer open twice per click; XRP and XLM are shown with no destination tag or memo.

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 2.2.1

- About and the shared interface files carry the GPL notice; the window resize edges no longer get in the way of the window buttons, and dialogs are centred.
- English: "Copy link".
- Legal: the in-app terms now say they are governed by Belgian law, like `TERMS.md`.

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 2.2.0

- License changed to GPL-3.0-or-later. Versions 2.1.1 and earlier stay under the PolyForm Noncommercial License 1.0.0.
- New legal files: `SECURITY.md` (private vulnerability reporting), `THIRD_PARTY_NOTICES.md`, `LICENSE.fr.md` (unofficial French summary), rewritten `TERMS.md`, `PRIVACY.md`, `TRADEMARK.md`, `CONTRIBUTING.md` and `NOTICE`. The installer ships `LICENSE`, `NOTICE`, `THIRD_PARTY_NOTICES.md` and `TRADEMARK.md`.
- Privacy fix: cleaned and edited JPEG copies no longer keep the small thumbnail stored in the JFIF header. The analysis lists it when a file has one.
- Privacy: after an edit, PixClean warns when the XMP block still holds a GPS location (editing copies XMP as it is; **Clean** removes it).
- About: source code link, GPL notice and "provided as is, without warranty"; the local paths list now includes the WebView2 cache folder and, if it still exists, the temporary folder of versions 2.0.2 and older.
- Crypto tips window: donation terms shown (voluntary, not a license fee, no refund, check address and network); XRP marked "no destination tag", XLM "no memo".
- Title bar: the resize edges no longer cover the minimize, maximize and close buttons, they are off while the window is maximized, and dialogs are centred again.
- Fix: the Discord and crypto tips buttons opened their target twice per click.
- French and English everywhere: metadata names and explanations, file sizes, window buttons, tooltips, placeholders, the file dialog filter and error messages now follow the language switch; a test checks that both languages have the same keys.
- Issues are welcome; pull requests are not accepted (issue templates added, the auto-close workflow removed).
- The build script no longer syncs the UI kit from a folder outside the repository.

## 2.1.1 and earlier

See the [GitHub Releases](https://github.com/Mr-Aurevo-X/PixClean/releases).
