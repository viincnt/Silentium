//! Italiano.

use super::Msg;

pub fn text(msg: Msg) -> &'static str {
    match msg {
        Msg::Settings => "Impostazioni",
        Msg::Docs => "Documentazione",
        Msg::Update => "Aggiorna",
        Msg::ProfileSettings => "Impostazioni dei profili",
        Msg::Appearance => "Aspetto",
        Msg::Profiles => "Profili",
        Msg::About => "Informazioni",
        Msg::AppearanceBlurb => "Tema, colori, font e la finestra stessa.",
        Msg::ProfilesBlurb => {
            "Come una nuova scheda avvia la sua shell. Il profilo integrato esegue la shell del tuo sistema."
        }
        Msg::AboutBlurb => "Che cos'è e su cosa gira.",
        Msg::Theme => "Tema",
        Msg::ModeSystem => "Sistema",
        Msg::ModeLight => "Chiaro",
        Msg::ModeDark => "Scuro",
        Msg::ColorMode => "Modalità",
        Msg::DarkTheme => "Tema scuro",
        Msg::LightTheme => "Tema chiaro",
        Msg::Modified => "modificato",
        Msg::CustomizeColors => "Personalizza i colori",
        Msg::CustomizeColorsBlurb => "Modifica i colori del tema in uso, o salvali come tema tuo.",
        Msg::ModeBlurb => "Chiaro, scuro, oppure segui il sistema.",
        Msg::DarkThemeBlurb => "Usato quando la finestra è scura.",
        Msg::LightThemeBlurb => "Usato quando la finestra è chiara.",
        Msg::FontBlurb => "I font a spaziatura fissa si adattano meglio a un terminale.",
        Msg::PaddingBlurb => "Spazio tra il bordo della finestra e il terminale.",
        Msg::Text => "Testo",
        Msg::ColorsBlurb => {
            "Modifica i colori del tema in uso. Scrivi un valore esadecimale, come #1e2024."
        }
        Msg::Background => "Sfondo",
        Msg::Foreground => "Testo",
        Msg::Cursor => "Cursore",
        Msg::Selection => "Selezione",
        Msg::AnsiColors => "Tavolozza del terminale",
        Msg::SaveTheme => "Salva come tema",
        Msg::ThemeNameHint => "Il mio tema",
        Msg::Search => "Cerca…",
        Msg::Monospace => "Spaziatura fissa",
        Msg::OtherFonts => "Altri font",
        Msg::Save => "Salva",
        Msg::Discard => "Annulla le modifiche",
        Msg::Delete => "Elimina tema",
        Msg::NameTaken => "Quel nome appartiene a un tema incluso nell'app.",
        Msg::NameEmpty => "Dai un nome al tema.",
        Msg::SaveFailed => "Non è stato possibile scrivere il tema.",
        Msg::Saved => "Salvato. Ora è negli elenchi dei temi.",
        Msg::Font => "Font",
        Msg::Size => "Dimensione",
        Msg::LineHeight => "Altezza della riga",
        Msg::Window => "Finestra",
        Msg::Opacity => "Opacità",
        Msg::OpacityNote => "Sotto il 100% il terminale mostra ciò che c'è dietro la finestra.",
        Msg::Blur => "Sfocatura",
        Msg::BlurNote => "Sfoca ciò che traspare, dove il sistema lo supporta.",
        Msg::Padding => "Margine interno",
        Msg::Language => "Lingua",
        Msg::LanguageNote => "Arriveranno altre lingue.",
        Msg::RestoreDefaults => "Ripristina i valori predefiniti",
        Msg::RestoreDefaultsBlurb => "Tema, colori, font, finestra e lingua tornano come erano.",
        Msg::Restore => "Ripristina",
        Msg::Reset => "Reimposta",
        Msg::BuiltIn => "Integrato",
        Msg::Custom => "Personalizzato",
        Msg::ProfileIcon => "Icona",
        Msg::ProfileColor => "Colore",
        Msg::IconsGeneral => "Generali",
        Msg::IconsSystems => "Shell e sistemi",
        Msg::IconsLanguages => "Linguaggi",
        Msg::IconsTools => "Strumenti e cloud",
        Msg::ColorAuto => "Auto",
        Msg::ColorMono => "Testo",
        Msg::ColorAutoNote => "Auto dà a un logo il colore del suo marchio.",
        Msg::NoCustomProfiles => "Nessun profilo personalizzato per ora",
        Msg::EnvVars => "Variabili d'ambiente",
        Msg::AddVariable => "Aggiungi variabile",
        Msg::EnvNameHint => "NOME",
        Msg::EnvValueHint => "valore",
        Msg::SetDefault => "Imposta come predefinito",
        Msg::SetDefaultBlurb => "Usa questo profilo quando crei nuove schede.",
        Msg::NewProfile => "Nuovo profilo",
        Msg::NewProfileName => "Profilo",
        Msg::DefaultBadge => "predefinito",
        Msg::Duplicate => "Duplica",
        Msg::DeleteProfile => "Elimina profilo",
        Msg::ProfileName => "Nome",
        Msg::ProfileNameHint => "Nome del profilo",
        Msg::Shell => "Shell",
        Msg::ShellHint => "$SHELL",
        Msg::Arguments => "Argomenti",
        Msg::ArgumentsHint => "Nessun argomento",
        Msg::StartsIn => "Parte da",
        Msg::StartsInHint => "Dove è stata aperta l'app",
        Msg::ProfilesNote => {
            if cfg!(target_os = "macos") {
                "Il profilo predefinito si apre con Cmd+T; gli altri sono nel menu della freccia accanto a +."
            } else {
                "Il profilo predefinito si apre con Ctrl+Maiusc+T; gli altri sono nel menu della freccia accanto a +."
            }
        }
        Msg::Terminal => "Terminale",
        Msg::Scrollback => "Cronologia",
        Msg::ScrollbackBlurb => {
            "Righe conservate per tornare indietro, in ogni scheda. Meno righe usano meno memoria."
        }
        Msg::ScrollbackOff => "Disattivata",
        Msg::ScrollbackLines => "righe",
        Msg::Shortcuts => "Scorciatoie",
        Msg::ShortcutsBlurb => "I tasti che guidano l'app. Fai clic su uno per cambiarlo.",
        Msg::ShortcutsNote => {
            if cfg!(target_os = "macos") {
                "Premi i nuovi tasti, o Esc per annullare. Una scorciatoia richiede ⌘, ⌃ o ⌥."
            } else {
                "Premi i nuovi tasti, o Esc per annullare. Una scorciatoia richiede Ctrl o Alt."
            }
        }
        Msg::PressKeys => "Premi i tasti…",
        Msg::NoShortcut => "Nessuna",
        Msg::ShortcutTaken => "Un'altra scorciatoia usa già quei tasti.",
        Msg::ShortcutNeedsModifier => {
            if cfg!(target_os = "macos") {
                "Usa ⌘, ⌃ o ⌥ insieme al tasto."
            } else {
                "Usa Ctrl o Alt insieme al tasto."
            }
        }
        Msg::ResetShortcut => "Reimposta",
        Msg::GroupTabs => "Schede",
        Msg::GroupTerminal => "Terminale",
        Msg::GroupApp => "App",
        Msg::GroupSystem => "Sistema",
        Msg::Or => "o",
        Msg::ResetAllShortcuts => "Reimposta tutto",
        Msg::KeyNewTab => "Nuova scheda",
        Msg::KeyCloseTab => "Chiudi scheda",
        Msg::KeyNextTab => "Scheda successiva",
        Msg::KeyPrevTab => "Scheda precedente",
        Msg::KeyOpenSettings => "Apri le impostazioni",
        Msg::KeyOpenAbout => "Informazioni su Silentium",
        Msg::KeyOpenDocs => "Apri la documentazione",
        Msg::KeyNormalMode => "Modalità normale (tasti di vi e Vimium)",
        Msg::KeyDebugHud => "Mostra il contatore dei fotogrammi",
        Msg::ShortcutsTabApp => "App",
        Msg::ShortcutsTabNormal => "Modalità normale",
        Msg::NormalKeysNote => {
            "Tasti della modalità normale, che ha una scorciatoia propria per attivarla in App. Fai clic su uno, scrivi i tasti (uno o due, come gg) e attendi un momento. Dentro la modalità normale, F1 li elenca."
        }
        Msg::NormalKeyTaken => "Un altro comando usa già quei tasti, o inizia con essi.",
        Msg::NormalKeyDigit => {
            "I numeri servono per le ripetizioni (5j), quindi un tasto non può iniziare con uno."
        }
        Msg::NormalKeyTooLong => "Una sequenza può avere al massimo tre tasti.",
        Msg::PressKeysThenWait => "Scrivi i tasti, poi attendi…",
        Msg::KeyQuit => "Esci da Silentium",
        Msg::KeyHide => "Nascondi Silentium",
        Msg::KeyHideOthers => "Nascondi le altre app",
        Msg::Updates => "Aggiornamenti",
        Msg::CheckForUpdates => "Cerca aggiornamenti",
        Msg::CheckAutomatically => "Cerca automaticamente",
        Msg::CheckAutomaticallyBlurb => {
            "Chiede a GitHub l'ultima versione all'apertura dell'app, e ogni poche ore dopo. Viene inviata solo la versione."
        }
        Msg::UpdateChecking => "Ricerca di aggiornamenti…",
        Msg::UpdateUpToDate => "Hai l'ultima versione.",
        Msg::UpdateAvailable => "è disponibile",
        Msg::UpdateInstall => "Scarica e installa",
        Msg::UpdateDownloading => "Download in corso",
        Msg::UpdateInstalling => "Installazione, l'app si riavvia alla fine…",
        Msg::UpdateFailed => "L'aggiornamento non è riuscito",
        Msg::UpdateNotes => "Novità",
        Msg::UpdateLater => "Più tardi",
        Msg::UpdateNotifyTitle => "Aggiornamento disponibile",
        Msg::Tagline => "Un emulatore di terminale scritto in Rust",
        Msg::Version => "Versione",
        Msg::SystemInformation => "Informazioni di sistema",
        Msg::OperatingSystem => "Sistema operativo",
        Msg::Architecture => "Architettura",
        Msg::Links => "Link",
        Msg::Credits => "Crediti",
        Msg::CreditsBlurb => {
            "I temi classici usano i colori pubblicati dai loro autori, tutti con licenza MIT."
        }
        Msg::ColorsBy => "Colori di",
        Msg::Flavor => "Variante",
        Msg::DocsDetail => "Scopri come funziona Silentium",
        Msg::Changelog => "Registro delle modifiche",
        Msg::ChangelogDetail => "Guarda le novità di questa versione",
        Msg::Open => "Apri",
        Msg::Copyright => "© 2026 Silentium. Open source con licenza MIT o Apache-2.0.",
    }
}
