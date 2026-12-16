<div align="center">
  <p>
    <a href="README.md">English</a> &nbsp;•&nbsp; <a href="README.fr.md"><b>Français</b></a>
  </p>

  <img src="assets/velox_icon.png" alt="Velox" width="180" />

  <h1>VELOX</h1>
  <p><strong>Une bibliothèque de jeux, un lanceur et un compteur de temps de jeu légers pour Windows, en Rust, avec une interface inspirée de l'époque romaine.</strong></p>

  <p>
    <img src="https://img.shields.io/badge/Version-2.0.0-A12B1E?style=for-the-badge" alt="Version 2.0.0" />
    <img src="https://img.shields.io/badge/Rust-2021-B08D4F?style=for-the-badge&logo=rust&logoColor=white" alt="Rust" />
    <img src="https://img.shields.io/badge/GUI-egui%200.31-1C1915?style=for-the-badge" alt="egui" />
    <img src="https://img.shields.io/badge/Base-SQLite-003B57?style=for-the-badge&logo=sqlite&logoColor=white" alt="SQLite" />
    <img src="https://img.shields.io/badge/Plateforme-Windows-1C1915?style=for-the-badge&logo=windows&logoColor=white" alt="Windows" />
    <img src="https://img.shields.io/badge/Licence-MIT-3F7A46?style=for-the-badge" alt="MIT" />
  </p>
</div>

---

## Présentation

**Velox** (*« rapide »* en latin) est la réécriture complète de l'ancien lanceur Python/PyQt6 en Rust. Il garde tous vos jeux au même endroit, les lance, mesure le temps passé sur chacun et affiche des statistiques claires.

L'interface reprend le thème romain : fond en marbre blanc, contours à l'encre noire, rouge pompéien et or antique, polices Marcellus et EB Garamond, et illustrations d'un buste en marbre et d'une colonne ionique. L'icône de Velox est un buste romain cybernétique avec des fissures d'or (kintsugi) et un casque ailé antique.

Toute l'application tient dans un seul exécutable (`Velox.exe`). Les images, les polices et l'icône sont intégrées dans le fichier.

---

## Fonctionnalités

### Bibliothèque de jeux
- Grille de cartes qui s'adapte à la taille de la fenêtre.
- Chaque carte affiche le nom du jeu, sa jaquette (ou un emblème romain), le temps de jeu total, la date de la dernière partie et trois boutons : **JOUER**, statistiques et modifier/paramètres.
- Si un jeu n'a pas de jaquette, Velox lui attribue au hasard l'un des **30 emblèmes romains** (colonne, couronne, torche, masque, casque, temple, épée, lyre, etc.).
- Quand l'icône d'un jeu est absente, l'emblème affiche les initiales du jeu.

### Ajouter des jeux
- **Scanner des dossiers** : choisissez un ou plusieurs dossiers. Velox les analyse, cherche les exécutables de jeux et propose le meilleur `.exe` pour chaque jeu.
- **Manuel (.exe)** : choisissez le fichier du jeu à la main, puis indiquez le nom, la jaquette et l'emblème.
- **IA (clé API)** : choisissez le dossier d'un jeu. Velox envoie la liste des exécutables à une IA (service compatible OpenAI) et elle choisit le vrai lanceur. La clé API, le modèle et l'URL de l'API se règlent dans **Paramètres** et sont enregistrés dans `velox.cfg`. Aucune clé n'est fournie avec Velox.

### Modifier et supprimer
- Renommer un jeu, changer son exécutable, sa jaquette ou son emblème (grille de 10 × 3 icônes et bouton **Aléatoire**).
- Supprimer un jeu après confirmation.

### Lancement et suivi du temps de jeu
- **JOUER** lance le jeu et enregistre une session.
- Velox suit le processus du jeu et ses processus enfants. La session se termine quand le jeu est vraiment fermé.
- Données enregistrées : date et heure de début, heure de fin, durée en secondes, dans une base SQLite locale.
- Les jeux qui demandent les droits administrateur sont lancés via Windows (UAC).
- Les raccourcis (`.lnk`, `.bat`, `.cmd`) sont acceptés.

### Statistiques par jeu
- Bandeau de résumé : temps total, nombre de sessions, durée moyenne, total du mois en cours.
- **Playtime quotidien** : graphique en barres des 30 derniers jours, avec le détail au survol.
- **Calendrier** : carte de chaleur mensuelle à 5 niveaux d'intensité, temps de jeu affiché dans chaque jour actif, navigation de mois en mois et liste des sessions d'un jour sélectionné.

### Statistiques globales
- **Comparatif par jeu** : graphique à 2 axes du temps de jeu (heures) par jeu, avec détail au survol et part du temps total.
- **Statistiques combinées** : chiffres clés (temps cumulé, nombre de jeux, sessions, moyenne, jeu favori), courbe d'activité combinée sur 30 jours et répartition du temps par jeu.

### Interface et thèmes
- Trois thèmes, modifiables dans les paramètres :
  - **Marbre Blanc** (par défaut)
  - **Parchemin**
  - **Nuit & Or**
- Fenêtre sans bordure avec barre de titre personnalisée, boutons réduire, agrandir et fermer.
- Interface en français.

### Zone de notification et instance unique
- La croix de fermeture peut masquer Velox dans la zone de notification (option dans les paramètres). Un clic gauche sur l'icône rouvre la fenêtre ; le menu propose **Ouvrir Velox** et **Éteindre Velox**.
- Si vous relancez Velox alors qu'il tourne déjà, la fenêtre existante revient au premier plan ; aucun second processus ne s'ouvre.

### Léger pour la machine
- Compilé en Rust avec les optimisations de release (`opt-level = "s"`, LTO, strip).
- Pas de moteur web, pas d'accès réseau, pas de publicité.

---

## Utilisation

1. Lancez `Velox.exe`.
2. Cliquez sur **+ AJOUTER** pour ajouter des jeux par scan de dossiers ou à la main.
3. Cliquez sur **JOUER** pour lancer un jeu. Velox compte le temps automatiquement à la fermeture du jeu.
4. Ouvrez les statistiques depuis une carte pour voir le graphique des 30 jours et le calendrier.
5. Ouvrez les statistiques globales depuis l'en-tête pour comparer tous les jeux.

### Fichiers créés à côté de `Velox.exe`
| Fichier | Rôle |
| --- | --- |
| `launcher.db` | Base SQLite : jeux et sessions |
| `velox.cfg` | Réglages : thème choisi, fermeture vers la zone de notification, clé/modèle/URL de l'IA |

Les jaquettes choisies restent où elles sont ; Velox enregistre seulement leur chemin.

---

## Compiler depuis les sources

Prérequis :
- Rust (stable), cible `x86_64-pc-windows-gnu` (voir `rust-toolchain.toml`).
- Chaîne d'outils MinGW-w64 (éditeur de liens, `windres` pour l'icône de l'exécutable).

```bash
cargo build --release
```

Le binaire est créé dans `target/release/velox.exe`. Copiez-le sous le nom `Velox.exe` à côté de votre base de données.

Remarques :
- `.cargo/config.toml` et `build.rs` pointent vers la chaîne MinGW utilisée pendant le développement. Modifiez les chemins selon votre installation.
- `build.rs` intègre `assets/velox.ico` comme icône de l'exécutable Windows. Régénérez le `.ico` à partir de `assets/velox_icon.png` si vous changez d'icône.

---

## Structure du projet

```
Velox/
├── Cargo.toml, build.rs, rust-toolchain.toml
├── src/
│   ├── main.rs         fenêtre, instance unique, icône de la fenêtre
│   ├── app.rs          état de l'application, en-tête, lancement et rafraîchissement
│   ├── db.rs           accès SQLite et migrations
│   ├── models.rs       types de données et mise en forme
│   ├── tracker.rs      lancement des jeux, suivi des processus, fin de session
│   ├── scan.rs         analyse des dossiers et détection des exécutables
│   ├── covers.rs       cache des images de jaquette
│   ├── emblems.rs      30 emblèmes romains vectoriels
│   ├── theme.rs        thèmes romains et polices intégrées
│   └── ui/             barre de titre, bibliothèque, ajout, édition, statistiques, statistiques globales, paramètres, composants
└── assets/
    ├── velox_icon.png, velox.ico, velox.rc
    ├── fonts/          Marcellus, EB Garamond
    └── roman/          buste en marbre, colonne ionique
```

---

## Technologies

- [eframe / egui](https://github.com/emilk/egui) 0.31 (moteur glow) pour l'interface.
- [rusqlite](https://github.com/rusqlite/rusqlite) 0.32 (SQLite intégré) pour le stockage.
- [chrono](https://github.com/chronotope/chrono) pour les dates et les heures.
- [image](https://github.com/image-rs/image) pour lire les images PNG/JPEG.
- [rfd](https://github.com/PolyMeilex/rfd) pour les fenêtres de choix de fichiers et de dossiers.
- [tray-icon](https://github.com/tauri-apps/tray-icon) pour l'icône de la zone de notification.
- [windows-sys](https://github.com/microsoft/windows-rs) pour les API Windows (identité dans la barre des tâches, vérification des processus).

---

## Licence

MIT
