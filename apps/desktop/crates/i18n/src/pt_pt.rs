//! Português (Portugal).

use super::Msg;

pub fn text(msg: Msg) -> &'static str {
    match msg {
        Msg::Settings => "Definições",
        Msg::Docs => "Documentação",
        Msg::Update => "Atualizar",
        Msg::ProfileSettings => "Definições dos perfis",
        Msg::Appearance => "Aspeto",
        Msg::Profiles => "Perfis",
        Msg::About => "Acerca de",
        Msg::AppearanceBlurb => "Tema, cores, tipo de letra e a própria janela.",
        Msg::ProfilesBlurb => {
            "Como um novo separador inicia a shell. O perfil integrado executa a shell do seu sistema."
        }
        Msg::AboutBlurb => "O que é isto e onde funciona.",
        Msg::Theme => "Tema",
        Msg::ModeSystem => "Sistema",
        Msg::ModeLight => "Claro",
        Msg::ModeDark => "Escuro",
        Msg::ColorMode => "Modo",
        Msg::DarkTheme => "Tema escuro",
        Msg::LightTheme => "Tema claro",
        Msg::Modified => "modificado",
        Msg::CustomizeColors => "Personalizar cores",
        Msg::CustomizeColorsBlurb => {
            "Edite as cores do tema em uso, ou guarde-as como o seu próprio tema."
        }
        Msg::ModeBlurb => "Claro, escuro, ou seguir o sistema.",
        Msg::DarkThemeBlurb => "Usado quando a janela é escura.",
        Msg::LightThemeBlurb => "Usado quando a janela é clara.",
        Msg::FontBlurb => "Os tipos de letra monoespaçados ajustam-se melhor a um terminal.",
        Msg::PaddingBlurb => "Espaço entre a margem da janela e o terminal.",
        Msg::Text => "Texto",
        Msg::ColorsBlurb => {
            "Edite as cores do tema em uso. Escreva um valor hexadecimal, como #1e2024."
        }
        Msg::Background => "Fundo",
        Msg::Foreground => "Texto",
        Msg::Cursor => "Cursor",
        Msg::Selection => "Seleção",
        Msg::AnsiColors => "Paleta do terminal",
        Msg::SaveTheme => "Guardar como tema",
        Msg::ThemeNameHint => "O meu tema",
        Msg::Search => "Procurar…",
        Msg::Monospace => "Monoespaçado",
        Msg::OtherFonts => "Outros tipos de letra",
        Msg::Save => "Guardar",
        Msg::Discard => "Descartar alterações",
        Msg::Delete => "Eliminar tema",
        Msg::NameTaken => "Esse nome pertence a um tema que já vem com a aplicação.",
        Msg::NameEmpty => "Dê um nome ao tema.",
        Msg::SaveFailed => "Não foi possível escrever o tema.",
        Msg::Saved => "Guardado. Já está nas listas de temas.",
        Msg::Font => "Tipo de letra",
        Msg::Size => "Tamanho",
        Msg::LineHeight => "Altura da linha",
        Msg::Window => "Janela",
        Msg::Opacity => "Opacidade",
        Msg::OpacityNote => "Abaixo de 100%, o terminal mostra o que está por trás da janela.",
        Msg::Blur => "Desfocagem",
        Msg::BlurNote => "Desfoca o que se vê por transparência, onde o sistema o permitir.",
        Msg::Padding => "Margem interior",
        Msg::Language => "Idioma",
        Msg::LanguageNote => "Virão mais idiomas.",
        Msg::RestoreDefaults => "Repor predefinições",
        Msg::RestoreDefaultsBlurb => {
            "O tema, as cores, o tipo de letra, a janela e o idioma voltam ao que eram de origem."
        }
        Msg::Restore => "Repor",
        Msg::Reset => "Repor",
        Msg::BuiltIn => "Integrado",
        Msg::Custom => "Personalizado",
        Msg::ProfileIcon => "Ícone",
        Msg::ProfileColor => "Cor",
        Msg::IconsGeneral => "Geral",
        Msg::IconsSystems => "Shells e sistemas",
        Msg::IconsLanguages => "Linguagens",
        Msg::IconsTools => "Ferramentas e nuvem",
        Msg::ColorAuto => "Auto",
        Msg::ColorMono => "Texto",
        Msg::ColorAutoNote => "Auto dá a um logótipo a cor da sua marca.",
        Msg::NoCustomProfiles => "Ainda não há perfis personalizados",
        Msg::EnvVars => "Variáveis de ambiente",
        Msg::AddVariable => "Adicionar variável",
        Msg::EnvNameHint => "NOME",
        Msg::EnvValueHint => "valor",
        Msg::SetDefault => "Definir como predefinido",
        Msg::SetDefaultBlurb => "Usar este perfil ao criar novos separadores.",
        Msg::NewProfile => "Novo perfil",
        Msg::NewProfileName => "Perfil",
        Msg::DefaultBadge => "predefinido",
        Msg::Duplicate => "Duplicar",
        Msg::DeleteProfile => "Eliminar perfil",
        Msg::ProfileName => "Nome",
        Msg::ProfileNameHint => "Nome do perfil",
        Msg::Shell => "Shell",
        Msg::ShellHint => "$SHELL",
        Msg::Arguments => "Argumentos",
        Msg::ArgumentsHint => "Sem argumentos",
        Msg::StartsIn => "Começa em",
        Msg::StartsInHint => "Onde a aplicação foi aberta",
        Msg::ProfilesNote => {
            if cfg!(target_os = "macos") {
                "O perfil predefinido abre com Cmd+T; os outros estão no menu da seta junto ao +."
            } else {
                "O perfil predefinido abre com Ctrl+Shift+T; os outros estão no menu da seta junto ao +."
            }
        }
        Msg::Terminal => "Terminal",
        Msg::Scrollback => "Histórico",
        Msg::ScrollbackBlurb => {
            "Linhas guardadas para recuar, em cada separador. Menos linhas usam menos memória."
        }
        Msg::ScrollbackOff => "Desativado",
        Msg::ScrollbackLines => "linhas",
        Msg::Shortcuts => "Atalhos",
        Msg::ShortcutsBlurb => "As teclas que controlam a aplicação. Clique numa para a mudar.",
        Msg::ShortcutsNote => {
            if cfg!(target_os = "macos") {
                "Prima as novas teclas, ou Esc para cancelar. Um atalho precisa de ⌘, ⌃ ou ⌥."
            } else {
                "Prima as novas teclas, ou Esc para cancelar. Um atalho precisa de Ctrl ou Alt."
            }
        }
        Msg::PressKeys => "Prima as teclas…",
        Msg::NoShortcut => "Nenhum",
        Msg::ShortcutTaken => "Outro atalho já usa essas teclas.",
        Msg::ShortcutNeedsModifier => {
            if cfg!(target_os = "macos") {
                "Use ⌘, ⌃ ou ⌥ com a tecla."
            } else {
                "Use Ctrl ou Alt com a tecla."
            }
        }
        Msg::ResetShortcut => "Repor",
        Msg::GroupTabs => "Separadores",
        Msg::GroupTerminal => "Terminal",
        Msg::GroupApp => "Aplicação",
        Msg::GroupSystem => "Sistema",
        Msg::Or => "ou",
        Msg::ResetAllShortcuts => "Repor tudo",
        Msg::KeyNewTab => "Novo separador",
        Msg::KeyCloseTab => "Fechar separador",
        Msg::KeyNextTab => "Separador seguinte",
        Msg::KeyPrevTab => "Separador anterior",
        Msg::KeyOpenSettings => "Abrir definições",
        Msg::KeyOpenAbout => "Acerca do Silentium",
        Msg::KeyOpenDocs => "Abrir a documentação",
        Msg::KeyNormalMode => "Modo normal (teclas do vi e do Vimium)",
        Msg::KeyDebugHud => "Mostrar o contador de fotogramas",
        Msg::ShortcutsTabApp => "Aplicação",
        Msg::ShortcutsTabNormal => "Modo normal",
        Msg::NormalKeysNote => {
            "Teclas do modo normal, que tem o seu próprio atalho para ligar, em Aplicação. Clique numa, escreva as teclas (uma ou duas, como gg) e aguarde um instante. Dentro do modo normal, F1 lista-as."
        }
        Msg::NormalKeyTaken => "Outro comando já usa essas teclas, ou começa por elas.",
        Msg::NormalKeyDigit => {
            "Os números servem para contagens (5j), pelo que uma tecla não pode começar por um."
        }
        Msg::NormalKeyTooLong => "Uma sequência pode ter no máximo três teclas.",
        Msg::PressKeysThenWait => "Escreva as teclas e aguarde…",
        Msg::KeyQuit => "Sair do Silentium",
        Msg::KeyHide => "Ocultar o Silentium",
        Msg::KeyHideOthers => "Ocultar as outras aplicações",
        Msg::Updates => "Atualizações",
        Msg::CheckForUpdates => "Procurar atualizações",
        Msg::CheckAutomatically => "Procurar automaticamente",
        Msg::CheckAutomaticallyBlurb => {
            "Pergunta ao GitHub pela última versão quando a aplicação abre, e a cada poucas horas depois. Só a versão é enviada."
        }
        Msg::UpdateChecking => "A procurar atualizações…",
        Msg::UpdateUpToDate => "Tem a última versão.",
        Msg::UpdateAvailable => "está disponível",
        Msg::UpdateInstall => "Descarregar e instalar",
        Msg::UpdateDownloading => "A descarregar",
        Msg::UpdateInstalling => "A instalar, a aplicação reinicia quando terminar…",
        Msg::UpdateFailed => "A atualização não funcionou",
        Msg::UpdateNotes => "Novidades",
        Msg::UpdateLater => "Mais tarde",
        Msg::UpdateNotifyTitle => "Atualização disponível",
        Msg::Tagline => "Um emulador de terminal escrito em Rust",
        Msg::Version => "Versão",
        Msg::SystemInformation => "Informações do sistema",
        Msg::OperatingSystem => "Sistema operativo",
        Msg::Architecture => "Arquitetura",
        Msg::Links => "Ligações",
        Msg::Credits => "Créditos",
        Msg::CreditsBlurb => {
            "Os temas clássicos usam as cores publicadas pelos seus autores, todas sob a licença MIT."
        }
        Msg::ColorsBy => "Cores de",
        Msg::Flavor => "Variante",
        Msg::DocsDetail => "Leia como funciona o Silentium",
        Msg::Changelog => "Registo de alterações",
        Msg::ChangelogDetail => "Veja as novidades desta versão",
        Msg::Open => "Abrir",
        Msg::Copyright => "© 2026 Silentium. Código aberto sob MIT ou Apache-2.0.",
    }
}
