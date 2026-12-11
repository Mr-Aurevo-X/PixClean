# PixClean

**Nettoyeur EXIF · GPS · XMP — 100 % local, 100 % gratuit.**
_EXIF · GPS · XMP metadata stripper — 100% local, 100% free._

© 2026 Mr-Aurevo-X · Windows · aucune télémétrie · mises à jour non garanties.

---

## Capture d'écran / Screenshot

![PixClean](docs/screenshots/ui.png)

## Télécharger / Download

**[➜ Dernière version (PixClean_x.y.z_x64-setup.exe)](https://github.com/Mr-Aurevo-X/PixClean/releases/latest)**

Téléchargez l'installeur `PixClean_<version>_x64-setup.exe` et lancez-le (installation par utilisateur, sans droits administrateur). Désinstallation : Paramètres Windows › Applications.
_Download the `PixClean_<version>_x64-setup.exe` installer and run it (per-user install, no admin rights). Uninstall from Windows Settings › Apps._

Windows peut afficher « potentiellement dangereux » : les binaires ne sont pas signés Authenticode (pas de certificat éditeur payant). C’est un avertissement de réputation SmartScreen, pas un verdict antivirus.  
_Windows may flag the app as potentially unsafe: binaries are not Authenticode-signed (no paid publisher certificate). That is a SmartScreen reputation warning, not an antivirus verdict._

---

## Fonctions / Features

- **Glisser-déposer** d'images JPEG · PNG · WebP (ou bouton « Ajouter »).
  _Drag & drop JPEG · PNG · WebP images (or "Add" button)._
- **Détection** : présence de métadonnées **EXIF**, **GPS**, **XMP**, commentaires.
  _Detects EXIF / GPS / XMP / comment metadata._
- **Panneau « Métadonnées présentes »** : dès qu'une image est sélectionnée, un
  panneau liste **chaque champ** avec son **nom en clair**, une **courte
  explication** (« GPS = localisation », « Artist = auteur »…) et sa **valeur
  actuelle**. État vide explicite : « Aucune métadonnée détectée ».
  _"Metadata present" panel: on selection, lists every field with a plain-language
  name, a short explanation and its current value; explicit empty state._
- **Ajout / édition** : formulaire toujours visible pour **ajouter ou modifier**
  **Auteur**, **Copyright**, **Description**, **Logiciel**, **Date de prise de vue**
  et les **coordonnées GPS** — même sur une image sans métadonnées. Puis
  **Enregistrer avec ces métadonnées** → copie `nom_edited.ext` (sans stripping).
  _Add / edit: always-visible form to add or change Author, Copyright, Description,
  Software, Capture date and GPS coordinates — even on a bare image. Save with this
  metadata → `name_edited.ext` copy (no stripping)._
- **Nettoyage sans perte** : supprime EXIF, GPS, XMP, IPTC, commentaires et blocs
  privés, sans ré-encoder l'image (pixels identiques, profil couleur et orientation
  conservés) ; enregistre une copie `nom_clean.ext`. **L'original n'est jamais modifié.**
  _Lossless cleaning: strips EXIF, GPS, XMP, IPTC, comments and private blocks without
  re-encoding (identical pixels, color profile and orientation kept); saves a
  `name_clean.ext` copy. The original is never touched._
- Aperçu miniature, taille, dimensions, format. Interface FR / EN.

100 % hors-ligne (Tauri + Rust). _100% offline (Tauri + Rust)._

---

## Légal / Legal

- **100 % local** : vos images ne quittent jamais votre PC.
- Seul appel réseau optionnel : vérif. de version GitHub Releases (désactivable dans **À propos**). Mises à jour non garanties.
- **100 % gratuit** pour usage personnel.
- **Mises à jour non garanties** (best-effort via GitHub Releases).
- Le nettoyage ne ré-encode pas l'image : aucune perte de qualité ; l'original
  reste disponible.
- Logiciel propriétaire — voir [`LICENSE`](./LICENSE).

---

## Build (dev)

Prérequis : Rust (stable), Node.js, WebView2 (inclus dans Windows 11).

```bat
Build.cmd
```

Produit `src-tauri\target\release\bundle\nsis\PixClean_<version>_x64-setup.exe`.
Lancement dev : `Lancer.cmd` (`npm run desktop`, rechargement de `ui/`).

- UI : `ui/` (HTML/JS d'origine) + `ui/tauri-bridge.js` (pont `invoke`).
- Moteur : `src-tauri/src/` (`containers.rs` = JPEG/PNG/WebP, `meta.rs` = analyse / édition).
- Tests : `cargo test` dans `src-tauri/`, puis `python tests/make_fixtures.py` et
  `python tests/verify.py <pixclean_cli.exe> <dossier>` (images synthétiques, comparaison avec l'ancien moteur Python).
- Ancienne version Python (pywebview + PyInstaller) : `_legacy-python/`. Détails : [`docs/MIGRATION-TAURI.md`](docs/MIGRATION-TAURI.md).

---

## Soutien / Support

Coups de pouce volontaires · optional tips (app remains free) :

[![Crypto](https://img.shields.io/badge/Crypto-dons_·_tips-f7931a?style=for-the-badge&logo=bitcoin&logoColor=050807&labelColor=050807)](https://github.com/Mr-Aurevo-X#user-content-support)

---

© 2026 Mr-Aurevo-X — all rights reserved.
---

Rêvée par **Mr-Aurevo-X**. Cursor a réalisé le rêve.

[Discord](https://discord.com/users/406891052516114442) · [Crypto tips](https://github.com/Mr-Aurevo-X#user-content-support)
