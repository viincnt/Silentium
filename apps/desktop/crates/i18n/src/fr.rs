//! Français.

use super::Msg;

pub fn text(msg: Msg) -> &'static str {
    match msg {
        Msg::Settings => "Réglages",
        Msg::Docs => "Documentation",
        Msg::Update => "Mise à jour",
        Msg::ProfileSettings => "Réglages des profils",
        Msg::Appearance => "Apparence",
        Msg::Profiles => "Profils",
        Msg::About => "À propos",
        Msg::AppearanceBlurb => "Thème, couleurs, police et la fenêtre elle-même.",
        Msg::ProfilesBlurb => {
            "Comment un nouvel onglet démarre son shell. Le profil intégré lance le shell de votre système."
        }
        Msg::AboutBlurb => "Ce que c'est, et sur quoi cela tourne.",
        Msg::Theme => "Thème",
        Msg::ModeSystem => "Système",
        Msg::ModeLight => "Clair",
        Msg::ModeDark => "Sombre",
        Msg::ColorMode => "Mode",
        Msg::DarkTheme => "Thème sombre",
        Msg::LightTheme => "Thème clair",
        Msg::Modified => "modifié",
        Msg::CustomizeColors => "Personnaliser les couleurs",
        Msg::CustomizeColorsBlurb => {
            "Modifiez les couleurs du thème utilisé, ou enregistrez-les comme votre propre thème."
        }
        Msg::ModeBlurb => "Clair, sombre, ou suivre le système.",
        Msg::DarkThemeBlurb => "Utilisé quand la fenêtre est sombre.",
        Msg::LightThemeBlurb => "Utilisé quand la fenêtre est claire.",
        Msg::FontBlurb => "Les polices à chasse fixe conviennent le mieux à un terminal.",
        Msg::PaddingBlurb => "Espace entre le bord de la fenêtre et le terminal.",
        Msg::Text => "Texte",
        Msg::ColorsBlurb => {
            "Modifiez les couleurs du thème utilisé. Saisissez une valeur hexadécimale, comme #1e2024."
        }
        Msg::Background => "Arrière-plan",
        Msg::Foreground => "Texte",
        Msg::Cursor => "Curseur",
        Msg::Selection => "Sélection",
        Msg::AnsiColors => "Palette du terminal",
        Msg::SaveTheme => "Enregistrer comme thème",
        Msg::ThemeNameHint => "Mon thème",
        Msg::Search => "Rechercher…",
        Msg::Monospace => "Chasse fixe",
        Msg::OtherFonts => "Autres polices",
        Msg::Save => "Enregistrer",
        Msg::Discard => "Annuler les modifications",
        Msg::Delete => "Supprimer le thème",
        Msg::NameTaken => "Ce nom appartient à un thème fourni avec l'app.",
        Msg::NameEmpty => "Donnez un nom au thème.",
        Msg::SaveFailed => "Impossible d'écrire le thème.",
        Msg::Saved => "Enregistré. Il est maintenant dans les listes de thèmes.",
        Msg::Font => "Police",
        Msg::Size => "Taille",
        Msg::LineHeight => "Hauteur de ligne",
        Msg::Window => "Fenêtre",
        Msg::Opacity => "Opacité",
        Msg::OpacityNote => "Sous 100 %, le terminal laisse voir ce qui est derrière la fenêtre.",
        Msg::Blur => "Flou",
        Msg::BlurNote => "Floute ce qui apparaît en transparence, là où le système le permet.",
        Msg::Padding => "Marge intérieure",
        Msg::Language => "Langue",
        Msg::LanguageNote => "D'autres langues viendront.",
        Msg::RestoreDefaults => "Rétablir les valeurs par défaut",
        Msg::RestoreDefaultsBlurb => {
            "Le thème, les couleurs, la police, la fenêtre et la langue reviennent à leur état d'origine."
        }
        Msg::Restore => "Rétablir",
        Msg::Reset => "Réinitialiser",
        Msg::BuiltIn => "Intégré",
        Msg::Custom => "Personnalisé",
        Msg::ProfileIcon => "Icône",
        Msg::ProfileColor => "Couleur",
        Msg::IconsGeneral => "Général",
        Msg::IconsSystems => "Shells et systèmes",
        Msg::IconsLanguages => "Langages",
        Msg::IconsTools => "Outils et cloud",
        Msg::ColorAuto => "Auto",
        Msg::ColorMono => "Texte",
        Msg::ColorAutoNote => "Auto donne à un logo la couleur de sa marque.",
        Msg::NoCustomProfiles => "Aucun profil personnalisé pour l'instant",
        Msg::EnvVars => "Variables d'environnement",
        Msg::AddVariable => "Ajouter une variable",
        Msg::EnvNameHint => "NOM",
        Msg::EnvValueHint => "valeur",
        Msg::SetDefault => "Définir par défaut",
        Msg::SetDefaultBlurb => "Utiliser ce profil pour les nouveaux onglets.",
        Msg::NewProfile => "Nouveau profil",
        Msg::NewProfileName => "Profil",
        Msg::DefaultBadge => "par défaut",
        Msg::Duplicate => "Dupliquer",
        Msg::DeleteProfile => "Supprimer le profil",
        Msg::ProfileName => "Nom",
        Msg::ProfileNameHint => "Nom du profil",
        Msg::Shell => "Shell",
        Msg::ShellHint => "$SHELL",
        Msg::Arguments => "Arguments",
        Msg::ArgumentsHint => "Aucun argument",
        Msg::StartsIn => "Démarre dans",
        Msg::StartsInHint => "Là où l'app a été ouverte",
        Msg::ProfilesNote => {
            if cfg!(target_os = "macos") {
                "Le profil par défaut s'ouvre avec Cmd+T ; les autres sont dans le menu du chevron à côté de +."
            } else {
                "Le profil par défaut s'ouvre avec Ctrl+Maj+T ; les autres sont dans le menu du chevron à côté de +."
            }
        }
        Msg::Terminal => "Terminal",
        Msg::Scrollback => "Historique",
        Msg::ScrollbackBlurb => {
            "Lignes conservées pour remonter, dans chaque onglet. Moins de lignes utilisent moins de mémoire."
        }
        Msg::ScrollbackOff => "Désactivé",
        Msg::ScrollbackLines => "lignes",
        Msg::Shortcuts => "Raccourcis",
        Msg::ShortcutsBlurb => "Les touches qui pilotent l'app. Cliquez sur l'une pour la changer.",
        Msg::ShortcutsNote => {
            if cfg!(target_os = "macos") {
                "Appuyez sur les nouvelles touches, ou sur Échap pour annuler. Un raccourci nécessite ⌘, ⌃ ou ⌥."
            } else {
                "Appuyez sur les nouvelles touches, ou sur Échap pour annuler. Un raccourci nécessite Ctrl ou Alt."
            }
        }
        Msg::PressKeys => "Appuyez sur les touches…",
        Msg::NoShortcut => "Aucun",
        Msg::ShortcutTaken => "Un autre raccourci utilise déjà ces touches.",
        Msg::ShortcutNeedsModifier => {
            if cfg!(target_os = "macos") {
                "Utilisez ⌘, ⌃ ou ⌥ avec la touche."
            } else {
                "Utilisez Ctrl ou Alt avec la touche."
            }
        }
        Msg::ResetShortcut => "Réinitialiser",
        Msg::GroupTabs => "Onglets",
        Msg::GroupTerminal => "Terminal",
        Msg::GroupApp => "App",
        Msg::GroupSystem => "Système",
        Msg::Or => "ou",
        Msg::ResetAllShortcuts => "Tout réinitialiser",
        Msg::KeyNewTab => "Nouvel onglet",
        Msg::KeyCloseTab => "Fermer l'onglet",
        Msg::KeyNextTab => "Onglet suivant",
        Msg::KeyPrevTab => "Onglet précédent",
        Msg::KeyOpenSettings => "Ouvrir les réglages",
        Msg::KeyOpenAbout => "À propos de Silentium",
        Msg::KeyOpenDocs => "Ouvrir la documentation",
        Msg::KeyNormalMode => "Mode normal (touches vi et Vimium)",
        Msg::KeyDebugHud => "Afficher le compteur d'images",
        Msg::ShortcutsTabApp => "App",
        Msg::ShortcutsTabNormal => "Mode normal",
        Msg::NormalKeysNote => {
            "Touches du mode normal, qui a son propre raccourci d'activation dans App. Cliquez sur l'une, tapez les touches (une ou deux, comme gg) et patientez un instant. Dans le mode normal, F1 les liste."
        }
        Msg::NormalKeyTaken => {
            "Une autre commande utilise déjà ces touches, ou commence par elles."
        }
        Msg::NormalKeyDigit => {
            "Les chiffres servent aux répétitions (5j) : une touche ne peut pas en commencer par un."
        }
        Msg::NormalKeyTooLong => "Une séquence peut avoir trois touches au maximum.",
        Msg::PressKeysThenWait => "Tapez les touches, puis patientez…",
        Msg::KeyQuit => "Quitter Silentium",
        Msg::KeyHide => "Masquer Silentium",
        Msg::KeyHideOthers => "Masquer les autres apps",
        Msg::Updates => "Mises à jour",
        Msg::CheckForUpdates => "Rechercher des mises à jour",
        Msg::CheckAutomatically => "Rechercher automatiquement",
        Msg::CheckAutomaticallyBlurb => {
            "Demande à GitHub la dernière version à l'ouverture de l'app, puis toutes les quelques heures. Seule la version est envoyée."
        }
        Msg::UpdateChecking => "Recherche de mises à jour…",
        Msg::UpdateUpToDate => "Vous avez la dernière version.",
        Msg::UpdateAvailable => "est disponible",
        Msg::UpdateInstall => "Télécharger et installer",
        Msg::UpdateDownloading => "Téléchargement",
        Msg::UpdateInstalling => "Installation, l'app redémarre à la fin…",
        Msg::UpdateFailed => "La mise à jour a échoué",
        Msg::UpdateNotes => "Nouveautés",
        Msg::UpdateLater => "Plus tard",
        Msg::UpdateNotifyTitle => "Mise à jour disponible",
        Msg::Tagline => "Un émulateur de terminal écrit en Rust",
        Msg::Version => "Version",
        Msg::SystemInformation => "Informations système",
        Msg::OperatingSystem => "Système d'exploitation",
        Msg::Architecture => "Architecture",
        Msg::Links => "Liens",
        Msg::Credits => "Crédits",
        Msg::CreditsBlurb => {
            "Les thèmes classiques utilisent les couleurs publiées par leurs auteurs, toutes sous licence MIT."
        }
        Msg::ColorsBy => "Couleurs de",
        Msg::Flavor => "Variante",
        Msg::DocsDetail => "Lire comment fonctionne Silentium",
        Msg::Changelog => "Journal des modifications",
        Msg::ChangelogDetail => "Voir les nouveautés de cette version",
        Msg::Open => "Ouvrir",
        Msg::Copyright => "© 2026 Silentium. Open source sous MIT ou Apache-2.0.",
    }
}
