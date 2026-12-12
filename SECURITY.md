# Security policy — PixClean

## Supported versions

Only the latest release on <https://github.com/Mr-Aurevo-X/PixClean/releases/latest> receives
security fixes. Please check that a problem still exists there before reporting it.

## Reporting a vulnerability

Please report security problems **privately**, never in a public issue, pull request or Discord
message:

1. Open <https://github.com/Mr-Aurevo-X/PixClean/security/advisories/new>
   (repository → **Security** tab → **Report a vulnerability**).
2. Describe the problem, the PixClean version, your Windows version and the steps to reproduce.
   A crafted test image helps; please do not send real photos of people or places.

What to expect: PixClean is a free project maintained by one person in their spare time. You
will get an answer as soon as possible, usually within a few days. Fixes ship as a new release,
credited to you in the release notes if you wish. There is no bug bounty.

## Scope

In scope, for example:

- a JPEG, PNG or WebP file whose **cleaned copy** (`*_clean`) still contains metadata that
  identifies the person or the place (EXIF, GPS, XMP, IPTC, comments, maker notes, embedded
  thumbnails, data after the end of the image…);
- PixClean **changing or replacing an existing file**: it must only ever create new `*_clean`
  or `*_edited` copies next to the original;
- a crafted image that crashes the app in a way that could run code, or makes it read or write
  outside the files you picked;
- PixClean sending data over the network other than what [`PRIVACY.md`](PRIVACY.md) describes
  (the only automatic request is the optional version check to `api.github.com`);
- the app opening a URL other than the official release page or the Discord link;
- a tampered settings file in `%LOCALAPPDATA%\Mr-Aurevo-X` leading to code execution.

Out of scope: metadata that is part of the image pixels themselves (a visible watermark, a
street sign in the photo), the ICC colour profile and the orientation flag that PixClean keeps
on purpose, problems that need an attacker who already runs code as your Windows user, modified
builds published by others, and the SmartScreen warning on unsigned builds.
