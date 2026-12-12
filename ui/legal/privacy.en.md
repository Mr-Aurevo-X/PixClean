Privacy — PixClean

Publisher: Mr-Aurevo-X · Product: PixClean

PixClean reads and cleans image metadata on your computer. No account, no analytics, no telemetry, no crash reporting. Mr-Aurevo-X runs no server and receives nothing from the app. Your images and their metadata never leave the PC.

1. Network
One automatic request, and only if "Check for new versions on GitHub" is on in About (on by default): shortly after start-up, GET https://api.github.com/repos/Mr-Aurevo-X/PixClean/releases/latest. GitHub (Microsoft) receives your IP address and the usual headers of the WebView2 engine (user agent, language). No image, no file name, no identifier.
Turn the option off in About: PixClean then makes no network request on its own.
Links you click open in your browser under those sites' own policies: "Open on GitHub" (github.com), "Discord" (discord.com). "Crypto tips" opens nothing: the address you choose is copied to the clipboard.

2. What is stored on this PC
- Cleaned and edited copies (name_clean.ext, name_edited.ext): next to the original image. The original is never changed or replaced.
- Language and update-check choice (file shared with other Mr-Aurevo-X apps; PixClean also reads the accent colour and theme from it): %LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json
- Version skipped in the update banner: %LOCALAPPDATA%\Mr-Aurevo-X\pixclean-settings.json
- WebView2 engine cache: %LOCALAPPDATA%\be.mraurevo.pixclean\
- Copied address or path: the Windows clipboard
PixClean keeps no history and no copy of the images you open. The "Local paths" section of About lists these places.
Versions 2.0.2 and older copied dropped images to %LOCALAPPDATA%\Mr-Aurevo-X\PixClean-tmp. If that folder still exists, About shows it and you can delete it.

3. Erase everything
1) Uninstall PixClean (Windows Settings › Apps).
2) Delete %LOCALAPPDATA%\be.mraurevo.pixclean\, %LOCALAPPDATA%\Mr-Aurevo-X\pixclean-settings.json and, if present, %LOCALAPPDATA%\Mr-Aurevo-X\PixClean-tmp\.
3) Delete %LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json only if no other Mr-Aurevo-X app still uses it.
4) Delete the _clean and _edited copies you no longer need.

4. Contact
https://github.com/Mr-Aurevo-X/PixClean/issues (public); security problems: SECURITY.md (private).
