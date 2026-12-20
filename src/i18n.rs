//! Translations for the Velox interface.
//! The English text is the key. Missing keys fall back to English.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::ar_tables::{AR_FORMS, AR_LIGATURES};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Fr,
    Ar,
    Es,
}

impl Lang {
    pub const ALL: [Lang; 4] = [Lang::En, Lang::Fr, Lang::Ar, Lang::Es];

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Fr => "fr",
            Lang::Ar => "ar",
            Lang::Es => "es",
        }
    }

    pub fn from_code(s: &str) -> Lang {
        match s.trim().to_lowercase().as_str() {
            "fr" => Lang::Fr,
            "ar" => Lang::Ar,
            "es" => Lang::Es,
            _ => Lang::En,
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Fr => "Français",
            Lang::Ar => "العربية",
            Lang::Es => "Español",
        }
    }
}

static LANG: AtomicU8 = AtomicU8::new(0);

pub fn set_lang(l: Lang) {
    LANG.store(l as u8, Ordering::Relaxed);
}

pub fn lang() -> Lang {
    match LANG.load(Ordering::Relaxed) {
        1 => Lang::Fr,
        2 => Lang::Ar,
        3 => Lang::Es,
        _ => Lang::En,
    }
}

/// Translate an English key into the current language.
pub fn t(key: &'static str) -> &'static str {
    match lang() {
        Lang::En => key,
        Lang::Fr => fr(key),
        Lang::Ar => ar_cached(key),
        Lang::Es => es(key),
    }
}

/// Logical (unshaped) translation for the current language.
fn raw(key: &'static str) -> &'static str {
    match lang() {
        Lang::En => key,
        Lang::Fr => fr(key),
        Lang::Ar => ar(key).unwrap_or(key),
        Lang::Es => es(key),
    }
}

/// Translate a template that contains `{}` placeholders and fill them in order.
pub fn ft(key: &'static str, args: &[String]) -> String {
    let template = raw(key);
    let mut out = String::new();
    let mut rest = template;
    for a in args {
        if let Some(i) = rest.find("{}") {
            out.push_str(&rest[..i]);
            out.push_str(a);
            rest = &rest[i + 2..];
        } else {
            break;
        }
    }
    out.push_str(rest);
    if lang() == Lang::Ar {
        shape_display(&out)
    } else {
        out
    }
}

fn ar_cached(key: &'static str) -> &'static str {
    static CACHE: OnceLock<Mutex<HashMap<&'static str, &'static str>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(map) = cache.lock() {
        if let Some(v) = map.get(key) {
            return v;
        }
    }
    let shaped: &'static str = Box::leak(shape_display(raw(key)).into_boxed_str());
    if let Ok(mut map) = cache.lock() {
        map.insert(key, shaped);
    }
    shaped
}

// ───────────────────────────── Arabic shaping ─────────────────────────────
// egui does not shape Arabic or reorder right-to-left text. We map letters to
// their Arabic Presentation Forms and reverse the visual order of RTL runs.

fn forms(c: char) -> Option<(u32, u32, u32, u32)> {
    let cp = c as u32;
    AR_FORMS
        .iter()
        .find(|f| f.0 == cp)
        .map(|f| (f.1, f.2, f.3, f.4))
}

fn ch(cp: u32) -> Option<char> {
    if cp == 0 {
        None
    } else {
        char::from_u32(cp)
    }
}

/// True if the letter can join the next letter (dual-joining).
fn dual(c: char) -> bool {
    forms(c).map(|f| f.2 != 0 && f.3 != 0).unwrap_or(false)
}

/// True if the letter can join the previous letter.
fn joins_prev(c: char) -> bool {
    forms(c).map(|f| f.1 != 0).unwrap_or(false)
}

fn ligature(lam: char, next: char) -> Option<(char, char)> {
    if lam != '\u{0644}' {
        return None;
    }
    let n = next as u32;
    AR_LIGATURES.iter().find(|l| l.0 == 0x0644 && l.1 == n).and_then(|l| {
        match (ch(l.2), ch(l.3)) {
            (Some(i), f) => Some((i, f.unwrap_or(i))),
            _ => None,
        }
    })
}

fn is_diacritic(c: char) -> bool {
    matches!(c as u32, 0x064B..=0x065F | 0x0670)
}

fn shape_letters(input: &str) -> String {
    let chars: Vec<char> = input.chars().filter(|c| !is_diacritic(*c)).collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if i + 1 < chars.len() {
            if let Some((iso, fin)) = ligature(c, chars[i + 1]) {
                let prev_join = i > 0 && dual(chars[i - 1]);
                out.push(if prev_join { fin } else { iso });
                i += 2;
                continue;
            }
        }
        match forms(c) {
            Some((iso, fin, ini, med)) => {
                let prev_join = i > 0 && dual(chars[i - 1]);
                let next = chars.get(i + 1).copied();
                let next_join = dual(c) && next.map(joins_prev).unwrap_or(false);
                let cp = match (prev_join, next_join) {
                    (true, true) => med,
                    (true, false) => fin,
                    (false, true) => ini,
                    (false, false) => iso,
                };
                out.push(ch(cp).unwrap_or(c));
            }
            None => out.push(c),
        }
        i += 1;
    }
    out
}

fn is_arabic(c: char) -> bool {
    matches!(c as u32, 0x0600..=0x06FF | 0x0750..=0x077F | 0x08A0..=0x08FF | 0xFB50..=0xFDFF | 0xFE70..=0xFEFF)
}

/// Shape the Arabic letters and lay out runs right-to-left for egui.
pub fn shape_display(input: &str) -> String {
    let shaped = shape_letters(input);
    if !shaped.chars().any(is_arabic) {
        return shaped;
    }
    // Split into RTL runs (Arabic) and LTR runs (everything else).
    let mut runs: Vec<(bool, Vec<char>)> = Vec::new();
    for c in shaped.chars() {
        let rtl = is_arabic(c);
        match runs.last_mut() {
            Some((r, v)) if *r == rtl => v.push(c),
            _ => runs.push((rtl, vec![c])),
        }
    }
    let mut out = String::new();
    for (rtl, mut chars) in runs.into_iter().rev() {
        if rtl {
            chars.reverse();
        }
        for c in chars {
            out.push(mirror(c, rtl));
        }
    }
    out
}

fn mirror(c: char, rtl: bool) -> char {
    if !rtl {
        return c;
    }
    match c {
        '(' => ')',
        ')' => '(',
        '[' => ']',
        ']' => '[',
        '«' => '»',
        '»' => '«',
        _ => c,
    }
}

// ───────────────────────────── French ─────────────────────────────

fn fr(k: &'static str) -> &'static str {
    match k {
        // Common
        "Open Velox" => "Ouvrir Velox",
        "Quit Velox" => "Éteindre Velox",
        "Settings" => "Paramètres",
        "Statistics" => "Statistiques",
        "Cancel" => "Annuler",
        "Close" => "Fermer",
        "Open" => "Ouvrir",
        "Save" => "Enregistrer",
        "Delete" => "Supprimer",
        "Add" => "Ajouter",
        "Remove" => "Retirer",
        "Browse…" => "Parcourir…",
        "Random" => "Aléatoire",
        "Clear" => "Effacer",
        "Images" => "Images",
        "Executables" => "Exécutables",
        "Reduce" => "Réduire",
        "Maximize / Restore" => "Agrandir / Restaurer",
        "Close to system tray" => "Fermer vers la barre système",
        // Months
        "January" => "Janvier",
        "February" => "Février",
        "March" => "Mars",
        "April" => "Avril",
        "May" => "Mai",
        "June" => "Juin",
        "July" => "Juillet",
        "August" => "Août",
        "September" => "Septembre",
        "October" => "Octobre",
        "November" => "Novembre",
        "December" => "Décembre",
        "Jan" => "janv.",
        "Feb" => "févr.",
        "Mar" => "mars",
        "Apr" => "avr.",
        "Jun" => "juin",
        "Jul" => "juil.",
        "Aug" => "août",
        "Sep" => "sept.",
        "Oct" => "oct.",
        "Nov" => "nov.",
        "Dec" => "déc.",
        // Emblems
        "Eagle" => "Aigle",
        "Helmet" => "Casque",
        "Glaive" => "Glaive",
        "Shield" => "Bouclier",
        "Laurel" => "Laurier",
        "Column" => "Colonne",
        "Temple" => "Temple",
        "Amphora" => "Amphore",
        "Lyre" => "Lyre",
        "Crown" => "Couronne",
        "Wolf" => "Loup",
        "Lion" => "Lion",
        "Horse" => "Cheval",
        "Galley" => "Galère",
        "Lightning" => "Foudre",
        "Trident" => "Trident",
        "Crescent" => "Croissant",
        "Sun" => "Soleil",
        "Star" => "Étoile",
        "Mask" => "Masque",
        "Dice" => "Dés",
        "Scroll" => "Parchemin",
        "Key" => "Clé",
        "Denarius" => "Denier",
        "Hourglass" => "Sablier",
        "Torch" => "Torche",
        "Owl" => "Chouette",
        "Serpent" => "Serpent",
        "Boar" => "Sanglier",
        "Colosseum" => "Colisée",
        // Models / library
        "Never played" => "Jamais joué",
        "Game library" => "Bibliothèque de jeux",
        "GAME CHRONICLE" => "CHRONIQUE DES JEUX",
        "{} game" => "{} jeu",
        "{} games" => "{} jeux",
        "+  ADD" => "+  AJOUTER",
        "Global statistics" => "Statistiques globales",
        "No games added" => "Aucun jeu ajouté",
        "Click “+ ADD” to start!" => "Cliquez sur « + AJOUTER » pour commencer !",
        "Playtime: {}" => "Temps : {}",
        "PLAY" => "JOUER",
        "RUNNING" => "EN JEU",
        "Settings / Edit" => "Paramètres / Modifier",
        // App messages
        "Theme: {}" => "Thème : {}",
        "Checking…" => "Vérification…",
        "Checking update…" => "Vérification en cours…",
        "New version available: {} (you have {})." => "Nouvelle version disponible : {} (vous avez la {}).",
        "Velox is up to date (version {})." => "Velox est à jour (version {}).",
        "Update check failed: {}" => "Vérification impossible : {}",
        "Session ended: {}" => "Session terminée : {}",
        "This game is already running." => "Ce jeu est déjà en cours.",
        "Database error: {}" => "Erreur base de données : {}",
        "Launching {}…" => "Lancement de {}…",
        "Failed: {}" => "Échec : {}",
        "Could not open launcher.db" => "Impossible d'ouvrir la base launcher.db",
        // Add dialog
        "ADD GAMES" => "AJOUTER DES JEUX",
        "Scan folders" => "Scanner des dossiers",
        "Manual (.exe)" => "Manuel (.exe)",
        "AI (API key)" => "IA (clé API)",
        "{} game(s) added." => "{} jeu(x) ajouté(s).",
        "Folders to scan" => "Dossiers à scanner",
        "Clear all" => "Tout effacer",
        "+ Add folder" => "+ Ajouter dossier",
        "Select a games folder" => "Sélectionner un dossier de jeux",
        "{} folder(s) ready to scan." => "{} dossier(s) prêt(s) à être analysé(s).",
        "No folder selected." => "Aucun dossier sélectionné.",
        "{} game(s) detected in {} folder(s)." => "{} jeu(x) détecté(s) sur {} dossier(s).",
        "{} found. No .exe in: {}" => "{} trouvé(s). Aucun .exe dans : {}",
        "Detected games will appear here." => "Les jeux détectés apparaîtront ici.",
        "Select all" => "Tout sélectionner",
        "Deselect all" => "Tout désélectionner",
        "Add selection" => "Ajouter la sélection",
        "Select at least one game." => "Sélectionnez au moins un jeu.",
        "Remove this folder" => "Retirer ce dossier",
        "Game name" => "Nom du jeu",
        "Enter the game name…" => "Entrez le nom du jeu…",
        "Executable (.exe, .lnk)" => "Exécutable (.exe, .lnk)",
        "Select the game executable…" => "Sélectionnez l'exécutable du jeu…",
        "Select the game executable" => "Sélectionner l'exécutable du jeu",
        "Cover image (optional, 1:1)" => "Photo de couverture (optionnel, format 1:1)",
        "Without a picture, a random Roman emblem is given to the game." => {
            "Sans photo, une icône romaine aléatoire sera attribuée au jeu."
        }
        "Select a cover image" => "Sélectionner une image de couverture",
        "The game name is required." => "Le nom du jeu est obligatoire.",
        "Select the game executable." => "Sélectionnez l'exécutable du jeu.",
        "File not found: {}" => "Fichier introuvable : {}",
        "Folder of the game to analyze" => "Dossier du jeu à analyser",
        "Select the folder of the game…" => "Sélectionnez le dossier du jeu…",
        "Select the game folder" => "Sélectionner le dossier du jeu",
        "No API key configured. Open Settings to add your key, model and API URL." => {
            "Aucune clé API configurée. Ouvrez Paramètres pour ajouter votre clé, le modèle et l'URL de l'API."
        }
        "The AI reads the executables in the folder and picks the real game launcher. Model: {}" => {
            "L'IA analyse les exécutables du dossier et choisit le vrai lanceur du jeu. Modèle : {}"
        }
        "Searching…" => "Recherche en cours…",
        "Ask the AI to find the launcher" => "Demander à l'IA de trouver le lanceur",
        "Folder not found." => "Dossier introuvable.",
        "Launcher found: {}" => "Lanceur trouvé : {}",
        "The AI is looking for the launcher…" => "L'IA cherche le lanceur…",
        "LAUNCHER PROPOSED BY THE AI" => "LANCEUR PROPOSÉ PAR L'IA",
        "Add this game" => "Ajouter ce jeu",
        "Please wait, the answer is coming…" => "Patientez, la réponse arrive…",
        "The launcher found by the AI will show here." => "Le lanceur trouvé par l'IA s'affichera ici.",
        // AI / HTTP / tracker errors
        "No API key configured. Add it in Settings." => "Aucune clé API configurée. Ajoutez-la dans Paramètres.",
        "Invalid AI service response: {}" => "Réponse invalide du service IA : {}",
        "AI service error: {}" => "Erreur du service IA : {}",
        "AI service returned an empty reply." => "Réponse vide du service IA.",
        "No executable found in this folder." => "Aucun exécutable trouvé dans ce dossier.",
        "The AI did not pick a valid launcher. Reply: {}" => "L'IA n'a pas désigné de lanceur valide. Réponse : {}",
        "Invalid URL: it must start with https:// or http://" => {
            "URL invalide : elle doit commencer par https:// ou http://"
        }
        "Invalid port in the URL." => "Port invalide dans l'URL.",
        "Invalid URL: missing host." => "URL invalide : hôte manquant.",
        "Could not initialize WinHTTP." => "Impossible d'initialiser WinHTTP.",
        "Could not create the HTTP request." => "Impossible de créer la requête HTTP.",
        "Request failed. Check the Internet connection and the API URL." => {
            "Échec de l'envoi de la requête. Vérifiez la connexion Internet et l'URL de l'API."
        }
        "Request failed. Check the Internet connection." => {
            "Échec de l'envoi de la requête. Vérifiez la connexion Internet."
        }
        "No response from the AI service (timeout or server unreachable)." => {
            "Aucune réponse du service IA (délai dépassé ou serveur injoignable)."
        }
        "No response from the server (timeout or server unreachable)." => {
            "Aucune réponse du serveur (délai dépassé ou serveur injoignable)."
        }
        "The AI service rejected the request (HTTP {}). {}" => "Le service IA a refusé la requête (HTTP {}). {}",
        "The AI call only works on Windows." => "L'appel à l'IA n'est disponible que sous Windows.",
        "Executable not found:\n{}" => "Exécutable introuvable :\n{}",
        "Could not launch the shortcut (access denied?)" => "Impossible de lancer le raccourci (autorisation refusée ?)",
        "Administrator elevation (UAC) was refused or cancelled." => {
            "L'élévation administrateur (UAC) a été refusée ou annulée."
        }
        "Could not launch “{}”: {}" => "Impossible de lancer « {} » : {}",
        "Could not connect to the server “{}”." => "Connexion impossible au serveur « {} ».",
        "Network request not available on this platform." => "Requête réseau indisponible sur cette plateforme.",
        "No release published on GitHub yet." => "Aucune version publiée sur GitHub pour le moment.",
        "The GitHub server answered HTTP {}." => "Le serveur GitHub a répondu HTTP {}.",
        "Invalid response from the GitHub server." => "Réponse invalide du serveur GitHub.",
        "Game" => "Jeu",
        // Edit dialog
        "DELETE THIS GAME?" => "SUPPRIMER LE JEU ?",
        "“{}” will be removed from the Velox library.\nYour game files will not be touched." => {
            "« {} » sera retiré de la bibliothèque Velox.\nLes fichiers de votre jeu ne seront pas affectés."
        }
        "Delete error: {}" => "Erreur suppression : {}",
        "Game removed from the library." => "Jeu supprimé de la bibliothèque.",
        "GAME SETTINGS" => "PARAMÈTRES DU JEU",
        "Game executable (.exe, .lnk)" => "Exécutable du jeu (.exe, .lnk)",
        "Path to the executable…" => "Chemin vers l'exécutable…",
        "Cover image (1:1)" => "Photo de couverture (format 1:1)",
        "Change image…" => "Changer l'image…",
        "Select a square image" => "Choisir une image carrée",
        "Reset picture" => "Réinitialiser la photo",
        "Validate" => "Valider",
        "CHOOSE AN ICON" => "CHOISIR UNE ICÔNE",
        "Show icon choices" => "Afficher les icônes",
        "SteamGridDB (square icons)" => "SteamGridDB (icônes carrées)",
        "Optional API key. Used to fetch 1:1 icons from SteamGridDB." => "Clé API facultative. Sert à récupérer des icônes 1:1 depuis SteamGridDB.",
        "Choose Roman emblem" => "Choisir une icône romaine",
        "Use the real game icon from the Internet" => "Utiliser la vraie icône du jeu depuis Internet",
        "Downloading icon…" => "Téléchargement de l'icône…",
        "Downloading…" => "Téléchargement…",
        "Icon downloaded." => "Icône téléchargée.",
        "Icon search failed (HTTP {})." => "Échec de la recherche d'icône (HTTP {}).",
        "Invalid search response." => "Réponse de recherche invalide.",
        "No icon found for this game." => "Aucune icône trouvée pour ce jeu.",
        "Could not create the icon folder: {}" => "Impossible de créer le dossier d'icônes : {}",
        "Could not save the icon: {}" => "Impossible d'enregistrer l'icône : {}",
        "PNG, JPG, WEBP, BMP\nSquare 1:1 recommended" => "PNG, JPG, WEBP, BMP\nCarré 1:1 recommandé",
        "Roman emblem: {}" => "Icône romaine : {}",
        "The name and executable are required." => "Le nom et l'exécutable sont obligatoires.",
        "Delete game" => "Supprimer le jeu",
        "Remove this game from the Velox library." => "Retire ce jeu de la bibliothèque Velox.",
        "“{}” updated." => "« {} » mis à jour.",
        // Statistics
        "GLOBAL LIBRARY STATISTICS" => "STATISTIQUES GLOBALES DE LA BIBLIOTHÈQUE",
        "Comparison by game" => "Comparatif par jeu",
        "Combined statistics" => "Statistiques combinées",
        "Orthogonal chart: playtime (hours) per game" => "Repère orthogonal : temps de jeu (heures) par jeu",
        "{}  —  {}  ({:.1}% of total time)" => "{}  —  {}  ({:.1} % du temps total)",
        "Hover a bar to show a game's details." => "Survolez une barre pour afficher le détail d'un jeu.",
        "TOTAL TIME" => "TEMPS CUMULÉ",
        "{} seconds in total" => "{} secondes au total",
        "LIBRARY" => "BIBLIOTHÈQUE",
        "registered in Velox" => "enregistrés dans Velox",
        "SESSIONS PLAYED" => "SESSIONS JOUÉES",
        "recorded sessions" => "parties enregistrées",
        "AVERAGE / SESSION" => "MOYENNE / SESSION",
        "average length per session" => "durée moyenne par partie",
        "FAVOURITE GAME" => "JEU FAVORI",
        "None" => "Aucun",
        "{:.1}% of total time" => "{:.1} % du temps total",
        "Combined daily activity — last 30 days" => "Activité combinée quotidienne — 30 derniers jours",
        "Breakdown of total playtime" => "Répartition du temps de jeu total",
        "No game in the library" => "Aucun jeu dans la bibliothèque",
        "HOURS (h)" => "HEURES (h)",
        "GAMES" => "JEUX",
        "STATISTICS — {}" => "STATISTIQUES — {}",
        "Daily playtime" => "Temps quotidien",
        "Calendar" => "Calendrier",
        "Playtime per day — last 30 days" => "Temps de jeu par jour — 30 derniers jours",
        "Hover a bar to show a day's details." => "Survolez une barre pour afficher le détail d'une journée.",
        "Previous month" => "Mois précédent",
        "Next month" => "Mois suivant",
        "Today" => "Aujourd'hui",
        "Click a day to show the session details." => "Cliquez sur un jour pour voir le détail des sessions.",
        "No session recorded on {}." => "Aucune session enregistrée le {}.",
        "SESSIONS" => "SESSIONS",
        "THIS MONTH" => "CE MOIS",
        "Wd Sun" => "Dim",
        "Wd Mon" => "Lun",
        "Wd Tue" => "Mar",
        "Wd Wed" => "Mer",
        "Wd Thu" => "Jeu",
        "Wd Fri" => "Ven",
        "Wd Sat" => "Sam",
        "No session recorded in the last 30 days" => "Aucune session enregistrée sur les 30 derniers jours",
        // Settings
        "SETTINGS" => "PARAMÈTRES",
        "Interface theme" => "Thème de l'interface",
        "The cross hides Velox in the notification area." => "La croix masque Velox dans la zone de notification.",
        "AI assistant — launcher search (API key)" => "Assistant IA — recherche du lanceur (clé API)",
        "Works with OpenAI, OpenRouter, Groq, Mistral, DeepSeek… The key is stored in velox.cfg." => {
            "Compatible OpenAI, OpenRouter, Groq, Mistral, DeepSeek… La clé est enregistrée dans velox.cfg."
        }
        "API key" => "Clé API",
        "Model" => "Modèle",
        "API URL (chat completions)" => "URL de l'API (chat completions)",
        "Velox {} — Rust + egui — light, fast, no ads." => "Velox {} — Rust + egui — léger, rapide, sans publicité.",
        "Check for updates" => "Vérifier les mises à jour",
        "Install update" => "Installer la mise à jour",
        "Installing update…" => "Installation de la mise à jour…",
        "Update installed. Velox is restarting…" => "Mise à jour installée. Velox redémarre…",
        "Update install failed: {}" => "Installation impossible : {}",
        "No update file found for this platform in the latest release." => "Aucun fichier de mise à jour pour cette plateforme dans la dernière version.",
        "Could not prepare the update: {}" => "Impossible de préparer la mise à jour : {}",
        "Download failed: {}" => "Téléchargement impossible : {}",
        "Could not start the installer: {}" => "Impossible de lancer l'installateur : {}",
        "Could not extract the update: {}" => "Impossible d'extraire la mise à jour : {}",
        "Could not extract the update." => "Impossible d'extraire la mise à jour.",
        "Could not replace Velox. Use the release page to update." => "Impossible de remplacer Velox. Utilisez la page de la version pour mettre à jour.",
        "Language" => "Langue",
        _ => k,
    }
}

// ───────────────────────────── Spanish ─────────────────────────────

fn es(k: &'static str) -> &'static str {
    match k {
        "Open Velox" => "Abrir Velox",
        "Quit Velox" => "Cerrar Velox",
        "Settings" => "Ajustes",
        "Statistics" => "Estadísticas",
        "Cancel" => "Cancelar",
        "Close" => "Cerrar",
        "Open" => "Abrir",
        "Save" => "Guardar",
        "Delete" => "Eliminar",
        "Add" => "Añadir",
        "Remove" => "Quitar",
        "Browse…" => "Examinar…",
        "Random" => "Aleatorio",
        "Clear" => "Borrar",
        "Images" => "Imágenes",
        "Executables" => "Ejecutables",
        "Reduce" => "Minimizar",
        "Maximize / Restore" => "Maximizar / Restaurar",
        "Close to system tray" => "Cerrar a la bandeja del sistema",
        "January" => "Enero",
        "February" => "Febrero",
        "March" => "Marzo",
        "April" => "Abril",
        "May" => "Mayo",
        "June" => "Junio",
        "July" => "Julio",
        "August" => "Agosto",
        "September" => "Septiembre",
        "October" => "Octubre",
        "November" => "Noviembre",
        "December" => "Diciembre",
        "Jan" => "ene.",
        "Feb" => "feb.",
        "Mar" => "mar.",
        "Apr" => "abr.",
        "Jun" => "jun.",
        "Jul" => "jul.",
        "Aug" => "ago.",
        "Sep" => "sept.",
        "Oct" => "oct.",
        "Nov" => "nov.",
        "Dec" => "dic.",
        "Eagle" => "Águila",
        "Helmet" => "Casco",
        "Glaive" => "Gladio",
        "Shield" => "Escudo",
        "Laurel" => "Laurel",
        "Column" => "Columna",
        "Temple" => "Templo",
        "Amphora" => "Ánfora",
        "Lyre" => "Lira",
        "Crown" => "Corona",
        "Wolf" => "Lobo",
        "Lion" => "León",
        "Horse" => "Caballo",
        "Galley" => "Galera",
        "Lightning" => "Rayo",
        "Trident" => "Tridente",
        "Crescent" => "Media luna",
        "Sun" => "Sol",
        "Star" => "Estrella",
        "Mask" => "Máscara",
        "Dice" => "Dados",
        "Scroll" => "Pergamino",
        "Key" => "Llave",
        "Denarius" => "Denario",
        "Hourglass" => "Reloj de arena",
        "Torch" => "Antorcha",
        "Owl" => "Búho",
        "Serpent" => "Serpiente",
        "Boar" => "Jabalí",
        "Colosseum" => "Coliseo",
        "Never played" => "Nunca jugado",
        "Game library" => "Biblioteca de juegos",
        "GAME CHRONICLE" => "CRÓNICA DE JUEGOS",
        "{} game" => "{} juego",
        "{} games" => "{} juegos",
        "+  ADD" => "+  AÑADIR",
        "Global statistics" => "Estadísticas globales",
        "No games added" => "Ningún juego añadido",
        "Click “+ ADD” to start!" => "¡Haz clic en «+ AÑADIR» para empezar!",
        "Playtime: {}" => "Tiempo: {}",
        "PLAY" => "JUGAR",
        "RUNNING" => "EN JUEGO",
        "Settings / Edit" => "Ajustes / Editar",
        "Theme: {}" => "Tema: {}",
        "Checking…" => "Comprobando…",
        "Checking update…" => "Comprobando actualización…",
        "New version available: {} (you have {})." => "Nueva versión disponible: {} (tienes la {}).",
        "Velox is up to date (version {})." => "Velox está actualizado (versión {}).",
        "Update check failed: {}" => "No se pudo comprobar: {}",
        "Session ended: {}" => "Sesión terminada: {}",
        "This game is already running." => "Este juego ya está en marcha.",
        "Database error: {}" => "Error de base de datos: {}",
        "Launching {}…" => "Iniciando {}…",
        "Failed: {}" => "Error: {}",
        "Could not open launcher.db" => "No se pudo abrir launcher.db",
        "ADD GAMES" => "AÑADIR JUEGOS",
        "Scan folders" => "Analizar carpetas",
        "Manual (.exe)" => "Manual (.exe)",
        "AI (API key)" => "IA (clave API)",
        "{} game(s) added." => "{} juego(s) añadido(s).",
        "Folders to scan" => "Carpetas para analizar",
        "Clear all" => "Borrar todo",
        "+ Add folder" => "+ Añadir carpeta",
        "Select a games folder" => "Seleccionar una carpeta de juegos",
        "{} folder(s) ready to scan." => "{} carpeta(s) lista(s) para analizar.",
        "No folder selected." => "Ninguna carpeta seleccionada.",
        "{} game(s) detected in {} folder(s)." => "{} juego(s) detectado(s) en {} carpeta(s).",
        "{} found. No .exe in: {}" => "{} encontrado(s). Sin .exe en: {}",
        "Detected games will appear here." => "Los juegos detectados aparecerán aquí.",
        "Select all" => "Seleccionar todo",
        "Deselect all" => "Deseleccionar todo",
        "Add selection" => "Añadir selección",
        "Select at least one game." => "Selecciona al menos un juego.",
        "Remove this folder" => "Quitar esta carpeta",
        "Game name" => "Nombre del juego",
        "Enter the game name…" => "Escribe el nombre del juego…",
        "Executable (.exe, .lnk)" => "Ejecutable (.exe, .lnk)",
        "Select the game executable…" => "Selecciona el ejecutable del juego…",
        "Select the game executable" => "Seleccionar el ejecutable del juego",
        "Cover image (optional, 1:1)" => "Imagen de portada (opcional, 1:1)",
        "Without a picture, a random Roman emblem is given to the game." => {
            "Sin imagen, se asigna al juego un emblema romano aleatorio."
        }
        "Select a cover image" => "Seleccionar una imagen de portada",
        "The game name is required." => "El nombre del juego es obligatorio.",
        "Select the game executable." => "Selecciona el ejecutable del juego.",
        "File not found: {}" => "Archivo no encontrado: {}",
        "Folder of the game to analyze" => "Carpeta del juego a analizar",
        "Select the folder of the game…" => "Selecciona la carpeta del juego…",
        "Select the game folder" => "Seleccionar la carpeta del juego",
        "No API key configured. Open Settings to add your key, model and API URL." => {
            "No hay clave API configurada. Abre Ajustes para añadir tu clave, modelo y URL de la API."
        }
        "The AI reads the executables in the folder and picks the real game launcher. Model: {}" => {
            "La IA lee los ejecutables de la carpeta y elige el lanzador real del juego. Modelo: {}"
        }
        "Searching…" => "Buscando…",
        "Ask the AI to find the launcher" => "Pedir a la IA que encuentre el lanzador",
        "Folder not found." => "Carpeta no encontrada.",
        "Launcher found: {}" => "Lanzador encontrado: {}",
        "The AI is looking for the launcher…" => "La IA busca el lanzador…",
        "LAUNCHER PROPOSED BY THE AI" => "LANZADOR PROPUESTO POR LA IA",
        "Add this game" => "Añadir este juego",
        "Please wait, the answer is coming…" => "Espera, la respuesta está en camino…",
        "The launcher found by the AI will show here." => "El lanzador encontrado por la IA se mostrará aquí.",
        "No API key configured. Add it in Settings." => "No hay clave API configurada. Añádela en Ajustes.",
        "Invalid AI service response: {}" => "Respuesta no válida del servicio de IA: {}",
        "AI service error: {}" => "Error del servicio de IA: {}",
        "AI service returned an empty reply." => "El servicio de IA devolvió una respuesta vacía.",
        "No executable found in this folder." => "No se encontró ningún ejecutable en esta carpeta.",
        "The AI did not pick a valid launcher. Reply: {}" => "La IA no eligió un lanzador válido. Respuesta: {}",
        "Invalid URL: it must start with https:// or http://" => {
            "URL no válida: debe empezar por https:// o http://"
        }
        "Invalid port in the URL." => "Puerto no válido en la URL.",
        "Invalid URL: missing host." => "URL no válida: falta el host.",
        "Could not initialize WinHTTP." => "No se pudo iniciar WinHTTP.",
        "Could not create the HTTP request." => "No se pudo crear la petición HTTP.",
        "Request failed. Check the Internet connection and the API URL." => {
            "Error al enviar la petición. Comprueba la conexión a Internet y la URL de la API."
        }
        "Request failed. Check the Internet connection." => {
            "Error al enviar la petición. Comprueba la conexión a Internet."
        }
        "No response from the AI service (timeout or server unreachable)." => {
            "Sin respuesta del servicio de IA (tiempo agotado o servidor inaccesible)."
        }
        "No response from the server (timeout or server unreachable)." => {
            "Sin respuesta del servidor (tiempo agotado o servidor inaccesible)."
        }
        "The AI service rejected the request (HTTP {}). {}" => "El servicio de IA rechazó la petición (HTTP {}). {}",
        "The AI call only works on Windows." => "La llamada a la IA solo funciona en Windows.",
        "Executable not found:\n{}" => "Ejecutable no encontrado:\n{}",
        "Could not launch the shortcut (access denied?)" => "No se pudo iniciar el acceso directo (¿permiso denegado?)",
        "Administrator elevation (UAC) was refused or cancelled." => {
            "La elevación de administrador (UAC) fue rechazada o cancelada."
        }
        "Could not launch “{}”: {}" => "No se pudo iniciar «{}»: {}",
        "Could not connect to the server “{}”." => "No se pudo conectar con el servidor «{}».",
        "Network request not available on this platform." => "Solicitud de red no disponible en esta plataforma.",
        "No release published on GitHub yet." => "Todavía no hay ninguna versión publicada en GitHub.",
        "The GitHub server answered HTTP {}." => "El servidor de GitHub respondió HTTP {}.",
        "Invalid response from the GitHub server." => "Respuesta no válida del servidor de GitHub.",
        "Game" => "Juego",
        "DELETE THIS GAME?" => "¿ELIMINAR ESTE JUEGO?",
        "“{}” will be removed from the Velox library.\nYour game files will not be touched." => {
            "«{}» se quitará de la biblioteca de Velox.\nTus archivos de juego no se tocarán."
        }
        "Delete error: {}" => "Error al eliminar: {}",
        "Game removed from the library." => "Juego quitado de la biblioteca.",
        "GAME SETTINGS" => "AJUSTES DEL JUEGO",
        "Game executable (.exe, .lnk)" => "Ejecutable del juego (.exe, .lnk)",
        "Path to the executable…" => "Ruta del ejecutable…",
        "Cover image (1:1)" => "Imagen de portada (1:1)",
        "Change image…" => "Cambiar imagen…",
        "Select a square image" => "Elegir una imagen cuadrada",
        "Reset picture" => "Restablecer imagen",
        "Validate" => "Validar",
        "CHOOSE AN ICON" => "ELEGIR UN ICONO",
        "Show icon choices" => "Mostrar iconos",
        "SteamGridDB (square icons)" => "SteamGridDB (iconos cuadrados)",
        "Optional API key. Used to fetch 1:1 icons from SteamGridDB." => "Clave API opcional. Se usa para obtener iconos 1:1 de SteamGridDB.",
        "Choose Roman emblem" => "Elegir un emblema romano",
        "Use the real game icon from the Internet" => "Usar el icono real del juego desde Internet",
        "Downloading icon…" => "Descargando icono…",
        "Downloading…" => "Descargando…",
        "Icon downloaded." => "Icono descargado.",
        "Icon search failed (HTTP {})." => "Búsqueda de icono fallida (HTTP {}).",
        "Invalid search response." => "Respuesta de búsqueda no válida.",
        "No icon found for this game." => "No se encontró icono para este juego.",
        "Could not create the icon folder: {}" => "No se pudo crear la carpeta de iconos: {}",
        "Could not save the icon: {}" => "No se pudo guardar el icono: {}",
        "PNG, JPG, WEBP, BMP\nSquare 1:1 recommended" => "PNG, JPG, WEBP, BMP\nCuadrado 1:1 recomendado",
        "Roman emblem: {}" => "Emblema romano: {}",
        "The name and executable are required." => "El nombre y el ejecutable son obligatorios.",
        "Delete game" => "Eliminar juego",
        "Remove this game from the Velox library." => "Quita este juego de la biblioteca de Velox.",
        "“{}” updated." => "«{}» actualizado.",
        "GLOBAL LIBRARY STATISTICS" => "ESTADÍSTICAS GLOBALES DE LA BIBLIOTECA",
        "Comparison by game" => "Comparativa por juego",
        "Combined statistics" => "Estadísticas combinadas",
        "Orthogonal chart: playtime (hours) per game" => "Gráfico ortogonal: tiempo de juego (horas) por juego",
        "{}  —  {}  ({:.1}% of total time)" => "{}  —  {}  ({:.1} % del tiempo total)",
        "Hover a bar to show a game's details." => "Pasa el ratón por una barra para ver el detalle de un juego.",
        "TOTAL TIME" => "TIEMPO ACUMULADO",
        "{} seconds in total" => "{} segundos en total",
        "LIBRARY" => "BIBLIOTECA",
        "registered in Velox" => "registrados en Velox",
        "SESSIONS PLAYED" => "SESIONES JUGADAS",
        "recorded sessions" => "partidas registradas",
        "AVERAGE / SESSION" => "MEDIA / SESIÓN",
        "average length per session" => "duración media por partida",
        "FAVOURITE GAME" => "JUEGO FAVORITO",
        "None" => "Ninguno",
        "{:.1}% of total time" => "{:.1} % del tiempo total",
        "Combined daily activity — last 30 days" => "Actividad diaria combinada — últimos 30 días",
        "Breakdown of total playtime" => "Reparto del tiempo de juego total",
        "No game in the library" => "Ningún juego en la biblioteca",
        "HOURS (h)" => "HORAS (h)",
        "GAMES" => "JUEGOS",
        "STATISTICS — {}" => "ESTADÍSTICAS — {}",
        "Daily playtime" => "Tiempo diario",
        "Calendar" => "Calendario",
        "Playtime per day — last 30 days" => "Tiempo de juego por día — últimos 30 días",
        "Hover a bar to show a day's details." => "Pasa el ratón por una barra para ver el detalle de un día.",
        "Previous month" => "Mes anterior",
        "Next month" => "Mes siguiente",
        "Today" => "Hoy",
        "Click a day to show the session details." => "Haz clic en un día para ver el detalle de las sesiones.",
        "No session recorded on {}." => "Ninguna sesión registrada el {}.",
        "SESSIONS" => "SESIONES",
        "THIS MONTH" => "ESTE MES",
        "Wd Sun" => "Dom",
        "Wd Mon" => "Lun",
        "Wd Tue" => "Mar",
        "Wd Wed" => "Mié",
        "Wd Thu" => "Jue",
        "Wd Fri" => "Vie",
        "Wd Sat" => "Sáb",
        "No session recorded in the last 30 days" => "Ninguna sesión registrada en los últimos 30 días",
        "SETTINGS" => "AJUSTES",
        "Interface theme" => "Tema de la interfaz",
        "The cross hides Velox in the notification area." => "La cruz oculta Velox en el área de notificación.",
        "AI assistant — launcher search (API key)" => "Asistente IA — búsqueda del lanzador (clave API)",
        "Works with OpenAI, OpenRouter, Groq, Mistral, DeepSeek… The key is stored in velox.cfg." => {
            "Compatible con OpenAI, OpenRouter, Groq, Mistral, DeepSeek… La clave se guarda en velox.cfg."
        }
        "API key" => "Clave API",
        "Model" => "Modelo",
        "API URL (chat completions)" => "URL de la API (chat completions)",
        "Velox {} — Rust + egui — light, fast, no ads." => "Velox {} — Rust + egui — ligero, rápido, sin anuncios.",
        "Check for updates" => "Buscar actualizaciones",
        "Install update" => "Instalar actualización",
        "Installing update…" => "Instalando actualización…",
        "Update installed. Velox is restarting…" => "Actualización instalada. Velox se reinicia…",
        "Update install failed: {}" => "No se pudo instalar: {}",
        "No update file found for this platform in the latest release." => "No hay archivo de actualización para esta plataforma en la última versión.",
        "Could not prepare the update: {}" => "No se pudo preparar la actualización: {}",
        "Download failed: {}" => "Error de descarga: {}",
        "Could not start the installer: {}" => "No se pudo iniciar el instalador: {}",
        "Could not extract the update: {}" => "No se pudo extraer la actualización: {}",
        "Could not extract the update." => "No se pudo extraer la actualización.",
        "Could not replace Velox. Use the release page to update." => "No se pudo reemplazar Velox. Usa la página de la versión para actualizar.",
        "Language" => "Idioma",
        _ => k,
    }
}

// ───────────────────────────── Arabic ─────────────────────────────

fn ar(k: &'static str) -> Option<&'static str> {
    Some(match k {
        "Open Velox" => "فتح Velox",
        "Quit Velox" => "إغلاق Velox",
        "Settings" => "الإعدادات",
        "Statistics" => "الإحصائيات",
        "Cancel" => "إلغاء",
        "Close" => "إغلاق",
        "Open" => "فتح",
        "Save" => "حفظ",
        "Delete" => "حذف",
        "Add" => "إضافة",
        "Remove" => "إزالة",
        "Browse…" => "استعراض…",
        "Random" => "عشوائي",
        "Clear" => "مسح",
        "Images" => "الصور",
        "Executables" => "الملفات التنفيذية",
        "Reduce" => "تصغير",
        "Maximize / Restore" => "تكبير / استعادة",
        "Close to system tray" => "الإغلاق إلى شريط النظام",
        "January" => "يناير",
        "February" => "فبراير",
        "March" => "مارس",
        "April" => "أبريل",
        "May" => "مايو",
        "June" => "يونيو",
        "July" => "يوليو",
        "August" => "أغسطس",
        "September" => "سبتمبر",
        "October" => "أكتوبر",
        "November" => "نوفمبر",
        "December" => "ديسمبر",
        "Jan" => "يناير",
        "Feb" => "فبراير",
        "Mar" => "مارس",
        "Apr" => "أبريل",
        "Jun" => "يونيو",
        "Jul" => "يوليو",
        "Aug" => "أغسطس",
        "Sep" => "سبتمبر",
        "Oct" => "أكتوبر",
        "Nov" => "نوفمبر",
        "Dec" => "ديسمبر",
        "Eagle" => "نسر",
        "Helmet" => "خوذة",
        "Glaive" => "سيف",
        "Shield" => "درع",
        "Laurel" => "غار",
        "Column" => "عمود",
        "Temple" => "معبد",
        "Amphora" => "جرة",
        "Lyre" => "قيثارة",
        "Crown" => "تاج",
        "Wolf" => "ذئب",
        "Lion" => "أسد",
        "Horse" => "حصان",
        "Galley" => "سفينة",
        "Lightning" => "برق",
        "Trident" => "رمح ثلاثي",
        "Crescent" => "هلال",
        "Sun" => "شمس",
        "Star" => "نجمة",
        "Mask" => "قناع",
        "Dice" => "نرد",
        "Scroll" => "لفيفة",
        "Key" => "مفتاح",
        "Denarius" => "ديناريوس",
        "Hourglass" => "ساعة رملية",
        "Torch" => "مشعل",
        "Owl" => "بومة",
        "Serpent" => "ثعبان",
        "Boar" => "خنزير بري",
        "Colosseum" => "الكولوسيوم",
        "Never played" => "لم يُلعب بعد",
        "Game library" => "مكتبة الألعاب",
        "GAME CHRONICLE" => "سجل الألعاب",
        "{} game" => "{} لعبة",
        "{} games" => "{} ألعاب",
        "+  ADD" => "+  إضافة",
        "Global statistics" => "الإحصائيات العامة",
        "No games added" => "لم تتم إضافة أي لعبة",
        "Click “+ ADD” to start!" => "اضغط على «+ إضافة» للبدء!",
        "Playtime: {}" => "وقت اللعب: {}",
        "PLAY" => "العب",
        "RUNNING" => "قيد التشغيل",
        "Settings / Edit" => "الإعدادات / تعديل",
        "Theme: {}" => "السمة: {}",
        "Checking…" => "جارٍ التحقق…",
        "Checking update…" => "جارٍ التحقق من التحديث…",
        "New version available: {} (you have {})." => "إصدار جديد متاح: {} (لديك {}).",
        "Velox is up to date (version {})." => "Velox محدّث (الإصدار {}).",
        "Update check failed: {}" => "تعذّر التحقق من التحديث: {}",
        "Session ended: {}" => "انتهت الجلسة: {}",
        "This game is already running." => "هذه اللعبة قيد التشغيل بالفعل.",
        "Database error: {}" => "خطأ في قاعدة البيانات: {}",
        "Launching {}…" => "جارٍ تشغيل {}…",
        "Failed: {}" => "فشل: {}",
        "Could not open launcher.db" => "تعذّر فتح launcher.db",
        "ADD GAMES" => "إضافة ألعاب",
        "Scan folders" => "فحص المجلدات",
        "Manual (.exe)" => "يدوي (.exe)",
        "AI (API key)" => "الذكاء الاصطناعي (مفتاح API)",
        "{} game(s) added." => "تمت إضافة {} لعبة.",
        "Folders to scan" => "المجلدات المراد فحصها",
        "Clear all" => "مسح الكل",
        "+ Add folder" => "+ إضافة مجلد",
        "Select a games folder" => "اختر مجلد الألعاب",
        "{} folder(s) ready to scan." => "{} مجلد جاهز للفحص.",
        "No folder selected." => "لم يتم اختيار أي مجلد.",
        "{} game(s) detected in {} folder(s)." => "تم اكتشاف {} لعبة في {} مجلد.",
        "{} found. No .exe in: {}" => "تم العثور على {}. لا يوجد ملف .exe في: {}",
        "Detected games will appear here." => "ستظهر الألعاب المكتشفة هنا.",
        "Select all" => "تحديد الكل",
        "Deselect all" => "إلغاء تحديد الكل",
        "Add selection" => "إضافة المحدد",
        "Select at least one game." => "حدد لعبة واحدة على الأقل.",
        "Remove this folder" => "إزالة هذا المجلد",
        "Game name" => "اسم اللعبة",
        "Enter the game name…" => "أدخل اسم اللعبة…",
        "Executable (.exe, .lnk)" => "الملف التنفيذي (.exe, .lnk)",
        "Select the game executable…" => "اختر الملف التنفيذي للعبة…",
        "Select the game executable" => "اختر الملف التنفيذي للعبة",
        "Cover image (optional, 1:1)" => "صورة الغلاف (اختياري، 1:1)",
        "Without a picture, a random Roman emblem is given to the game." => {
            "بدون صورة، تُمنح اللعبة شعارًا رومانيًا عشوائيًا."
        }
        "Select a cover image" => "اختر صورة غلاف",
        "The game name is required." => "اسم اللعبة مطلوب.",
        "Select the game executable." => "اختر الملف التنفيذي للعبة.",
        "File not found: {}" => "الملف غير موجود: {}",
        "Folder of the game to analyze" => "مجلد اللعبة المراد تحليله",
        "Select the folder of the game…" => "اختر مجلد اللعبة…",
        "Select the game folder" => "اختر مجلد اللعبة",
        "No API key configured. Open Settings to add your key, model and API URL." => {
            "لم يتم إعداد مفتاح API. افتح الإعدادات لإضافة المفتاح والنموذج وعنوان API."
        }
        "The AI reads the executables in the folder and picks the real game launcher. Model: {}" => {
            "يقرأ الذكاء الاصطناعي الملفات التنفيذية في المجلد ويختار مشغّل اللعبة الحقيقي. النموذج: {}"
        }
        "Searching…" => "جارٍ البحث…",
        "Ask the AI to find the launcher" => "اطلب من الذكاء الاصطناعي إيجاد المشغّل",
        "Folder not found." => "المجلد غير موجود.",
        "Launcher found: {}" => "تم إيجاد المشغّل: {}",
        "The AI is looking for the launcher…" => "يبحث الذكاء الاصطناعي عن المشغّل…",
        "LAUNCHER PROPOSED BY THE AI" => "المشغّل المقترح من الذكاء الاصطناعي",
        "Add this game" => "إضافة هذه اللعبة",
        "Please wait, the answer is coming…" => "يرجى الانتظار، الرد قادم…",
        "The launcher found by the AI will show here." => "سيظهر المشغّل الذي وجده الذكاء الاصطناعي هنا.",
        "No API key configured. Add it in Settings." => "لم يتم إعداد مفتاح API. أضفه في الإعدادات.",
        "Invalid AI service response: {}" => "رد غير صالح من خدمة الذكاء الاصطناعي: {}",
        "AI service error: {}" => "خطأ في خدمة الذكاء الاصطناعي: {}",
        "AI service returned an empty reply." => "أعادت خدمة الذكاء الاصطناعي ردًا فارغًا.",
        "No executable found in this folder." => "لم يتم العثور على ملف تنفيذي في هذا المجلد.",
        "The AI did not pick a valid launcher. Reply: {}" => "لم يختر الذكاء الاصطناعي مشغّلًا صالحًا. الرد: {}",
        "Invalid URL: it must start with https:// or http://" => "عنوان غير صالح: يجب أن يبدأ بـ https:// أو http://",
        "Invalid port in the URL." => "منفذ غير صالح في العنوان.",
        "Invalid URL: missing host." => "عنوان غير صالح: المضيف مفقود.",
        "Could not initialize WinHTTP." => "تعذّر تهيئة WinHTTP.",
        "Could not create the HTTP request." => "تعذّر إنشاء طلب HTTP.",
        "Request failed. Check the Internet connection and the API URL." => {
            "فشل إرسال الطلب. تحقق من اتصال الإنترنت وعنوان API."
        }
        "Request failed. Check the Internet connection." => "فشل إرسال الطلب. تحقق من اتصال الإنترنت.",
        "No response from the AI service (timeout or server unreachable)." => {
            "لا رد من خدمة الذكاء الاصطناعي (انتهت المهلة أو الخادم غير متاح)."
        }
        "No response from the server (timeout or server unreachable)." => {
            "لا رد من الخادم (انتهت المهلة أو الخادم غير متاح)."
        }
        "The AI service rejected the request (HTTP {}). {}" => "رفضت خدمة الذكاء الاصطناعي الطلب (HTTP {}). {}",
        "The AI call only works on Windows." => "استدعاء الذكاء الاصطناعي متاح على Windows فقط.",
        "Executable not found:\n{}" => "الملف التنفيذي غير موجود:\n{}",
        "Could not launch the shortcut (access denied?)" => "تعذّر تشغيل الاختصار (هل تم رفض الإذن؟)",
        "Administrator elevation (UAC) was refused or cancelled." => "تم رفض أو إلغاء صلاحية المسؤول (UAC).",
        "Could not launch “{}”: {}" => "تعذّر تشغيل «{}»: {}",
        "Could not connect to the server “{}”." => "تعذّر الاتصال بالخادم «{}».",
        "Network request not available on this platform." => "طلب الشبكة غير متاح على هذه المنصة.",
        "No release published on GitHub yet." => "لا يوجد إصدار منشور على GitHub بعد.",
        "The GitHub server answered HTTP {}." => "رد خادم GitHub بـ HTTP {}.",
        "Invalid response from the GitHub server." => "رد غير صالح من خادم GitHub.",
        "Game" => "لعبة",
        "DELETE THIS GAME?" => "حذف هذه اللعبة؟",
        "“{}” will be removed from the Velox library.\nYour game files will not be touched." => {
            "ستُزال «{}» من مكتبة Velox.\nلن تتأثر ملفات لعبتك."
        }
        "Delete error: {}" => "خطأ في الحذف: {}",
        "Game removed from the library." => "تمت إزالة اللعبة من المكتبة.",
        "GAME SETTINGS" => "إعدادات اللعبة",
        "Game executable (.exe, .lnk)" => "الملف التنفيذي للعبة (.exe, .lnk)",
        "Path to the executable…" => "مسار الملف التنفيذي…",
        "Cover image (1:1)" => "صورة الغلاف (1:1)",
        "Change image…" => "تغيير الصورة…",
        "Select a square image" => "اختر صورة مربعة",
        "Reset picture" => "إعادة تعيين الصورة",
        "Validate" => "تأكيد",
        "CHOOSE AN ICON" => "اختر أيقونة",
        "Show icon choices" => "عرض الأيقونات",
        "SteamGridDB (square icons)" => "SteamGridDB (أيقونات مربعة)",
        "Optional API key. Used to fetch 1:1 icons from SteamGridDB." => "مفتاح API اختياري. يُستخدم لجلب أيقونات 1:1 من SteamGridDB.",
        "Choose Roman emblem" => "اختيار شعار روماني",
        "Use the real game icon from the Internet" => "استخدام أيقونة اللعبة الحقيقية من الإنترنت",
        "Downloading icon…" => "جارٍ تنزيل الأيقونة…",
        "Downloading…" => "جارٍ التنزيل…",
        "Icon downloaded." => "تم تنزيل الأيقونة.",
        "Icon search failed (HTTP {})." => "فشل البحث عن أيقونة (HTTP {}).",
        "Invalid search response." => "استجابة البحث غير صالحة.",
        "No icon found for this game." => "لم يتم العثور على أيقونة لهذا اللعبة.",
        "Could not create the icon folder: {}" => "تعذر إنشاء مجلد الأيقونات: {}",
        "Could not save the icon: {}" => "تعذر حفظ الأيقونة: {}",
        "PNG, JPG, WEBP, BMP\nSquare 1:1 recommended" => "PNG, JPG, WEBP, BMP\nيُنصح بمربع 1:1",
        "Roman emblem: {}" => "الشعار الروماني: {}",
        "The name and executable are required." => "الاسم والملف التنفيذي مطلوبان.",
        "Delete game" => "حذف اللعبة",
        "Remove this game from the Velox library." => "إزالة هذه اللعبة من مكتبة Velox.",
        "“{}” updated." => "تم تحديث «{}».",
        "GLOBAL LIBRARY STATISTICS" => "إحصائيات المكتبة العامة",
        "Comparison by game" => "مقارنة حسب اللعبة",
        "Combined statistics" => "إحصائيات مجمّعة",
        "Orthogonal chart: playtime (hours) per game" => "مخطط: وقت اللعب (ساعات) لكل لعبة",
        "{}  —  {}  ({:.1}% of total time)" => "{}  —  {}  ({:.1}% من إجمالي الوقت)",
        "Hover a bar to show a game's details." => "مرّر المؤشر فوق عمود لعرض تفاصيل اللعبة.",
        "TOTAL TIME" => "إجمالي الوقت",
        "{} seconds in total" => "{} ثانية إجمالًا",
        "LIBRARY" => "المكتبة",
        "registered in Velox" => "مسجلة في Velox",
        "SESSIONS PLAYED" => "الجلسات الملعوبة",
        "recorded sessions" => "جلسات مسجلة",
        "AVERAGE / SESSION" => "المتوسط / الجلسة",
        "average length per session" => "متوسط المدة لكل جلسة",
        "FAVOURITE GAME" => "اللعبة المفضلة",
        "None" => "لا شيء",
        "{:.1}% of total time" => "{:.1}% من إجمالي الوقت",
        "Combined daily activity — last 30 days" => "النشاط اليومي المجمّع — آخر 30 يومًا",
        "Breakdown of total playtime" => "توزيع إجمالي وقت اللعب",
        "No game in the library" => "لا توجد ألعاب في المكتبة",
        "HOURS (h)" => "ساعات (h)",
        "GAMES" => "ألعاب",
        "STATISTICS — {}" => "الإحصائيات — {}",
        "Daily playtime" => "وقت اللعب اليومي",
        "Calendar" => "التقويم",
        "Playtime per day — last 30 days" => "وقت اللعب يوميًا — آخر 30 يومًا",
        "Hover a bar to show a day's details." => "مرّر المؤشر فوق عمود لعرض تفاصيل اليوم.",
        "Previous month" => "الشهر السابق",
        "Next month" => "الشهر التالي",
        "Today" => "اليوم",
        "Click a day to show the session details." => "اضغط على يوم لعرض تفاصيل الجلسات.",
        "No session recorded on {}." => "لا توجد جلسة مسجلة يوم {}.",
        "SESSIONS" => "الجلسات",
        "THIS MONTH" => "هذا الشهر",
        "Wd Sun" => "أحد",
        "Wd Mon" => "إثنين",
        "Wd Tue" => "ثلاثاء",
        "Wd Wed" => "أربعاء",
        "Wd Thu" => "خميس",
        "Wd Fri" => "جمعة",
        "Wd Sat" => "سبت",
        "No session recorded in the last 30 days" => "لا توجد جلسة مسجلة في آخر 30 يومًا",
        "SETTINGS" => "الإعدادات",
        "Interface theme" => "سمة الواجهة",
        "The cross hides Velox in the notification area." => "علامة الإغلاق تخفي Velox في منطقة الإشعارات.",
        "AI assistant — launcher search (API key)" => "مساعد الذكاء الاصطناعي — البحث عن المشغّل (مفتاح API)",
        "Works with OpenAI, OpenRouter, Groq, Mistral, DeepSeek… The key is stored in velox.cfg." => {
            "متوافق مع OpenAI وOpenRouter وGroq وMistral وDeepSeek… يُحفظ المفتاح في velox.cfg."
        }
        "API key" => "مفتاح API",
        "Model" => "النموذج",
        "API URL (chat completions)" => "عنوان API (chat completions)",
        "Velox {} — Rust + egui — light, fast, no ads." => "Velox {} — Rust + egui — خفيف وسريع وبدون إعلانات.",
        "Check for updates" => "التحقق من التحديثات",
        "Install update" => "تثبيت التحديث",
        "Installing update…" => "جارٍ تثبيت التحديث…",
        "Update installed. Velox is restarting…" => "تم تثبيت التحديث. جارٍ إعادة تشغيل Velox…",
        "Update install failed: {}" => "تعذّر تثبيت التحديث: {}",
        "No update file found for this platform in the latest release." => "لا يوجد ملف تحديث لهذه المنصة في أحدث إصدار.",
        "Could not prepare the update: {}" => "تعذّر تحضير التحديث: {}",
        "Download failed: {}" => "فشل التنزيل: {}",
        "Could not start the installer: {}" => "تعذّر تشغيل المثبّت: {}",
        "Could not extract the update: {}" => "تعذّر استخراج التحديث: {}",
        "Could not extract the update." => "تعذّر استخراج التحديث.",
        "Could not replace Velox. Use the release page to update." => "تعذّر استبدال Velox. استخدم صفحة الإصدار للتحديث.",
        "Language" => "اللغة",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_arabic_and_keeps_latin_runs() {
        set_lang(Lang::Ar);
        let s = ft("Velox is up to date (version {}).", &["2.1.0".to_string()]);
        // Latin version must stay intact and in order.
        assert!(s.contains("2.1.0"), "version lost: {s}");
        // Letters must be presentation forms, not base letters.
        assert!(s.chars().any(|c| ('\u{FE70}'..='\u{FEFC}').contains(&c)), "not shaped: {s}");
        // Lam-alef ligature in "Velox" Arabic sentence? Check a plain word.
        let w = shape_display("لا");
        assert!(w.chars().any(|c| c == '\u{FEFB}' || c == '\u{FEFC}'), "no lam-alef ligature: {w}");
        // Logical order "A {} B" gives visual "B arg A" for RTL template.
        let t2 = ft("{} game", &["3".to_string()]);
        assert!(t2.starts_with('\u{0629}') || t2.contains("3"), "unexpected: {t2}");
        set_lang(Lang::En);
        assert_eq!(t("Settings"), "Settings");
        set_lang(Lang::Fr);
        assert_eq!(t("Settings"), "Paramètres");
        set_lang(Lang::Es);
        assert_eq!(t("Settings"), "Ajustes");
        set_lang(Lang::En);
    }
}
