Confidentialité — PixClean

Éditeur : Mr-Aurevo-X · Produit : PixClean

PixClean lit et nettoie les métadonnées des images sur votre ordinateur. Pas de compte, pas de statistiques, pas de télémétrie, pas de rapport de plantage. Mr-Aurevo-X n'a aucun serveur et ne reçoit rien de l'app. Vos images et leurs métadonnées ne quittent jamais le PC.

1. Réseau
Une seule requête automatique, et seulement si « Vérifier les nouvelles versions sur GitHub » est activé dans À propos (activé par défaut) : peu après le démarrage, GET https://api.github.com/repos/Mr-Aurevo-X/PixClean/releases/latest. GitHub (Microsoft) reçoit votre adresse IP et les en-têtes habituels du moteur WebView2 (user agent, langue). Aucune image, aucun nom de fichier, aucun identifiant.
Décochez l'option dans À propos : PixClean ne fait alors plus aucune requête de lui-même.
Liens cliqués, ouverts dans votre navigateur et soumis à la politique de ces sites : « Ouvrir sur GitHub » (github.com), « Discord » (discord.com). « Dons crypto » n'ouvre rien : l'adresse choisie est copiée dans le presse-papiers.

2. Ce qui est enregistré sur ce PC
- Copies nettoyées et éditées (nom_clean.ext, nom_edited.ext) : à côté de l'image d'origine. L'original n'est jamais modifié ni remplacé.
- Langue et choix de vérification des versions (fichier partagé avec les autres apps Mr-Aurevo-X ; PixClean y lit aussi la couleur d'accent et le thème) : %LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json
- Version ignorée dans le bandeau de mise à jour : %LOCALAPPDATA%\Mr-Aurevo-X\pixclean-settings.json
- Cache du moteur WebView2 : %LOCALAPPDATA%\be.mraurevo.pixclean\
- Adresse ou chemin copiés : le presse-papiers Windows
PixClean ne garde aucun historique ni aucune copie des images ouvertes. La section « Chemins locaux » d'À propos liste ces emplacements.
Les versions 2.0.2 et antérieures copiaient les images déposées dans %LOCALAPPDATA%\Mr-Aurevo-X\PixClean-tmp. Si ce dossier existe encore, À propos l'affiche et vous pouvez le supprimer.

3. Tout effacer
1) Désinstaller PixClean (Paramètres Windows › Applications).
2) Supprimer %LOCALAPPDATA%\be.mraurevo.pixclean\, %LOCALAPPDATA%\Mr-Aurevo-X\pixclean-settings.json et, s'il existe, %LOCALAPPDATA%\Mr-Aurevo-X\PixClean-tmp\.
3) Supprimer %LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json seulement si aucune autre app Mr-Aurevo-X ne l'utilise.
4) Supprimer les copies _clean et _edited dont vous n'avez plus besoin.

4. Contact
https://github.com/Mr-Aurevo-X/PixClean/issues (public) ; failles de sécurité : SECURITY.md (privé).
