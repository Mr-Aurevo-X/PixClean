# Privacy — PixClean

Publisher: Mr-Aurevo-X · Product: PixClean

PixClean reads and cleans image metadata on your computer. It has no account, no analytics, no
telemetry and no crash reporting. Mr-Aurevo-X runs no server and receives nothing from the app.
Your images and their metadata never leave the PC.

## 1. Network

| When | Request | Who receives it | What is sent |
|---|---|---|---|
| About one second after start-up, **only if** "Check for new versions on GitHub" is on in **About** (on by default) | `GET https://api.github.com/repos/Mr-Aurevo-X/PixClean/releases/latest` | GitHub (Microsoft) | Your IP address and the usual headers of the Microsoft Edge WebView2 browser engine (user agent, language). No image, no file name, no identifier. |

Turn the check off in **About**: PixClean then makes no network request on its own.

Nothing else leaves the PC by itself. Links you click open in your default browser and are then
governed by those sites' own policies:

- **Open on GitHub** (update banner): the release page on `github.com`;
- **Discord**: `discord.com`;
- **Crypto tips**: nothing is opened; the address you choose is copied to the clipboard.

## 2. What is stored on this PC

| What | Where |
|---|---|
| Cleaned and edited copies of your images (`name_clean.ext`, `name_edited.ext`) | Next to the original image. The original is never changed or replaced. |
| Language, update-check choice (shared with other Mr-Aurevo-X apps; PixClean also reads the accent colour and theme from it) | `%LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json` |
| A version you chose to skip in the update banner | `%LOCALAPPDATA%\Mr-Aurevo-X\pixclean-settings.json` |
| Cache of the WebView2 browser engine | `%LOCALAPPDATA%\be.mraurevo.pixclean\` |
| Address or path you copy | The Windows clipboard |

PixClean keeps no history and no copy of the images you open: the list is forgotten when you
close the app. **About** lists the paths above.

Versions 2.0.2 and older (Python) copied dropped images to
`%LOCALAPPDATA%\Mr-Aurevo-X\PixClean-tmp` and wrote their cleaned copies to your Downloads
folder. PixClean 2.1 and later no longer do this. If that folder still exists, **About** shows it
and you can delete it.

## 3. How to erase everything

1. Uninstall PixClean from Windows Settings › Apps.
2. Delete `%LOCALAPPDATA%\be.mraurevo.pixclean\`, `%LOCALAPPDATA%\Mr-Aurevo-X\pixclean-settings.json`
   and, if present, `%LOCALAPPDATA%\Mr-Aurevo-X\PixClean-tmp\`.
3. Delete `%LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json` only if no other Mr-Aurevo-X app
   still uses it.
4. Delete the `*_clean` and `*_edited` copies you no longer need.

## 4. Contact

<https://github.com/Mr-Aurevo-X/PixClean/issues> (public) or, for security problems,
[SECURITY.md](SECURITY.md) (private).
