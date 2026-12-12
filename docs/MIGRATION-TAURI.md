# PixClean — migration Python → Tauri v2 (plan)

Statut : plan écrit avant le code (2026-12-11). L'ancienne version Python est dans l'historique Git.

## Ce que fait l'app Python (v2.0.2)

| Fonction | Python (Pillow) |
|---|---|
| Formats | JPEG, PNG, WebP (`.jpg .jpeg .png .webp`) |
| Ajout | dialogue natif multi-sélection, ou glisser-déposer (fichier envoyé en base64 → copie temporaire dans `%LOCALAPPDATA%\Mr-Aurevo-X\PixClean-tmp`) |
| Analyse | format, dimensions, taille, miniature 240 px (orientation EXIF appliquée), présence EXIF / GPS / XMP / texte / ICC, nombre de champs |
| Aperçu | panneau « Métadonnées présentes » : groupes EXIF, GPS, XMP, Texte / commentaires, ICC, libellé FR + explication par champ |
| Nettoyage | **ré-encode** l'image depuis ses pixels (JPEG q95, WebP q95, PNG optimize) → copie `nom_clean.ext` ; perd aussi le profil ICC, l'orientation EXIF, le DPI |
| Édition | Auteur, Copyright, Description, Logiciel, Date, GPS lat/lon (ou effacer GPS) → copie `nom_edited.ext` (JPEG/WebP ré-encodés q95 ; PNG : chunks texte + eXIf) |
| Lot | « Nettoyer tout » sur la liste |
| Sortie | à côté de l'original ; fichiers glissés → Téléchargements. L'original n'est jamais modifié, pas d'écrasement (`_clean_2`…) |
| Divers | fenêtre sans bordure (barre maison), réglages suite (`user-settings.json` : langue, accent, thème, vérif. GitHub), dons crypto (copie d'adresse), lien Discord, vérif. de version GitHub (mise à jour in-app désactivée : ouvre la page Releases) |

## Choix Tauri

- `frontendDist: "../ui"` : l'UI existante est servie telle quelle (pas de Vite). `withGlobalTauri: true`.
- `ui/tauri-bridge.js` (nouveau, chargé avant les autres scripts) recrée `window.pywebview.api` au-dessus de `invoke()` et déclenche `pywebviewready` : `app.js`, `hub-chrome.js`, `suite-boot.js`, `support-crypto.js` restent quasi inchangés. `ui/vendor/pc-command-kit` et `ui/legal` ne sont pas touchés.
- Fenêtre : `decorations: false` ; déplacement / redimensionnement / min / max / fermer via l'API fenêtre Tauri (`startDragging`, `startResizeDragging`).
- Glisser-déposer : événement natif Tauri `tauri://drag-drop` → **vrais chemins** → analyse en place (plus de copie temporaire base64).
- Dialogue : `tauri-plugin-dialog` (multi-sélection, filtre images). Ouverture d'URL / dossier : `tauri-plugin-opener`. Presse-papiers : `arboard`.
- Vérif. de version : `fetch` de l'API GitHub depuis le pont JS (CSP `connect-src https://api.github.com`), pas de client HTTP en Rust.

## Métadonnées : nettoyage SANS ré-encodage

L'app Python ré-encodait (perte de qualité). La version Rust travaille au niveau du conteneur : les données image (scans JPEG, IDAT PNG, VP8/VP8L WebP) sont recopiées octet pour octet. Parseurs maison (quelques dizaines de lignes chacun) plutôt qu'`img-parts`, pour contrôler précisément la liste blanche et couper les données après la fin d'image JPEG.

| Format | Gardé | Retiré |
|---|---|---|
| JPEG | SOI, APP0 `JFIF`, APP2 `ICC_PROFILE`, APP14 `Adobe` (transformée couleur), DQT/DHT/SOF/DRI/SOS + données, EOI | APP1 (EXIF, XMP, XMP étendu), APP13 (Photoshop / IPTC), COM, APP2 MPF/FPXR, tout autre APPn, **toute donnée après EOI** (images secondaires MPF, trailers constructeur) |
| PNG | IHDR, PLTE, IDAT, IEND, tRNS, gAMA, cHRM, sRGB, iCCP, sBIT, bKGD, pHYs, hIST, cICP, mDCv, cLLi, acTL/fcTL/fdAT (APNG), tout chunk critique inconnu | eXIf, tEXt, zTXt, iTXt (dont XMP), tIME, tout chunk auxiliaire inconnu |
| WebP | VP8 / VP8L / VP8X / ALPH / ANIM / ANMF / ICCP | EXIF, XMP, chunks inconnus ; drapeaux VP8X EXIF/XMP remis à zéro |

Profil ICC **conservé** (non identifiant, évite un décalage de couleurs sur les photos Display P3 / Adobe RGB). Si l'image avait une orientation EXIF ≠ 1, un EXIF minimal ne contenant que `Orientation` est réécrit pour que la photo ne s'affiche pas couchée (le Python la perdait).

Crates :

- `kamadak-exif` 0.6 — lecture EXIF/GPS (noms, valeurs lisibles) et écriture du bloc TIFF pour l'édition (`exif::experimental::Writer`).
- `image` 0.25 (features `jpeg`, `png`, `webp`) — décodage **uniquement** pour la miniature et les dimensions ; jamais pour écrire le fichier de sortie.
- `flate2` — lecture des chunks PNG zTXt / iTXt compressés.
- `base64` — miniature en data URL.

Édition (`*_edited`) : le bloc EXIF est relu, les 5 champs texte + GPS sont remplacés, puis réécrit dans le conteneur, toujours sans ré-encodage. PNG : chunks texte `Artist`, `Copyright`, `Description`, `Software`, `Creation Time` comme en Python, plus eXIf. WebP sans VP8X : un chunk VP8X est créé.

## Tests

Images de test générées dans `tests/fixtures/` (script Python avec Pillow + EXIF/GPS/XMP/IPTC/COM/texte PNG), jamais sur des photos réelles. Vérifications :
1. plus d'EXIF/GPS/XMP/IPTC/texte après nettoyage (relecture Pillow + recherche d'octets) ;
2. pixels décodés identiques à l'original (Pillow), et même données compressées octet pour octet ;
3. comparaison faite pendant la migration avec l'ancien `_strip_path` Python (pixels différents en JPEG/WebP à cause du ré-encodage) ; ce script de comparaison a été retiré avec l'ancienne version.
Tests unitaires Rust sur les parseurs (`cargo test`).

## Build

`npm run build` → `src-tauri/target/release/bundle/nsis/PixClean_<ver>_x64-setup.exe`. Installation par utilisateur (`currentUser`), FR/EN, comme TimeTools.
