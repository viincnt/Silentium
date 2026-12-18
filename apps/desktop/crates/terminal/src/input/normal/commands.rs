//! What normal mode can do, and the keys that do each thing at first.

/// A thing a key sequence makes normal mode do.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cmd {
    Left,
    Down,
    Up,
    Right,
    WordNext,
    WordPrev,
    WordEnd,
    BigWordNext,
    BigWordPrev,
    BigWordEnd,
    LineStart,
    LineFirst,
    LineEnd,
    ScreenTop,
    ScreenMiddle,
    ScreenBottom,
    ParagraphUp,
    ParagraphDown,
    Bracket,
    Top,
    Bottom,
    HalfDown,
    HalfUp,
    PageDown,
    PageUp,
    SearchForward,
    SearchBackward,
    NextMatch,
    PrevMatch,
    Visual,
    VisualLine,
    VisualBlock,
    Yank,
    YankLine,
    Hints,
    HintsCopy,
    SetMark,
    JumpMark,
    Paste,
    Help,
    Cancel,
    Leave,
}

/// Where a command is listed in the settings.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NormalGroup {
    Move,
    Scroll,
    Search,
    Select,
    Other,
}

impl NormalGroup {
    pub const ALL: [Self; 5] = [
        Self::Move,
        Self::Scroll,
        Self::Search,
        Self::Select,
        Self::Other,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Move => "Moving the cursor",
            Self::Scroll => "Scrolling",
            Self::Search => "Searching",
            Self::Select => "Selecting and copying",
            Self::Other => "Links, marks and the rest",
        }
    }
}

pub struct NormalCommand {
    /// What `settings.toml` calls it.
    pub id: &'static str,
    pub group: NormalGroup,
    /// The name the settings and the help show.
    pub label: &'static str,
    /// The sequences that run it at first: `"gg"`, `"<c-d>"`.
    pub defaults: &'static [&'static str],
    pub cmd: Cmd,
}

impl Cmd {
    /// Whether the command only exists while text is being selected: `y`
    /// copies the selection there, and starts `yy` and `yf` elsewhere.
    pub const fn visual_only(self) -> bool {
        matches!(self, Self::Yank)
    }
}

impl NormalCommand {
    /// Whether this command's `mine` and `other`'s `theirs` cannot both be in
    /// use: they are typed in the same situation and one starts the other.
    pub fn clashes(&self, mine: &str, other: &NormalCommand, theirs: &str) -> bool {
        self.cmd.visual_only() == other.cmd.visual_only()
            && super::keymap::sequences_clash(mine, theirs)
    }
}

macro_rules! command {
    ($id:literal, $group:ident, $label:literal, [$($key:literal),*], $cmd:ident) => {
        NormalCommand {
            id: $id,
            group: NormalGroup::$group,
            label: $label,
            defaults: &[$($key),*],
            cmd: Cmd::$cmd,
        }
    };
}

pub static NORMAL_COMMANDS: [NormalCommand; 42] = [
    command!("left", Move, "Left", ["h", "<left>"], Left),
    command!("down", Move, "Down", ["j", "<down>"], Down),
    command!("up", Move, "Up", ["k", "<up>"], Up),
    command!("right", Move, "Right", ["l", "<right>"], Right),
    command!("word_next", Move, "Next word", ["w"], WordNext),
    command!("word_prev", Move, "Previous word", ["b"], WordPrev),
    command!("word_end", Move, "End of the word", ["e"], WordEnd),
    command!(
        "bigword_next",
        Move,
        "Next word, spaces only",
        ["W"],
        BigWordNext
    ),
    command!(
        "bigword_prev",
        Move,
        "Previous word, spaces only",
        ["B"],
        BigWordPrev
    ),
    command!(
        "bigword_end",
        Move,
        "End of the word, spaces only",
        ["E"],
        BigWordEnd
    ),
    command!("line_start", Move, "Start of the line", ["0"], LineStart),
    command!(
        "line_first",
        Move,
        "First character of the line",
        ["^"],
        LineFirst
    ),
    command!("line_end", Move, "End of the line", ["$"], LineEnd),
    command!("screen_top", Move, "Top of the screen", ["H"], ScreenTop),
    command!(
        "screen_middle",
        Move,
        "Middle of the screen",
        ["M"],
        ScreenMiddle
    ),
    command!(
        "screen_bottom",
        Move,
        "Bottom of the screen",
        ["L"],
        ScreenBottom
    ),
    command!(
        "paragraph_up",
        Move,
        "Previous paragraph",
        ["{"],
        ParagraphUp
    ),
    command!(
        "paragraph_down",
        Move,
        "Next paragraph",
        ["}"],
        ParagraphDown
    ),
    command!("bracket", Move, "Matching bracket", ["%"], Bracket),
    command!("top", Scroll, "Top of the history", ["gg", "<home>"], Top),
    command!(
        "bottom",
        Scroll,
        "Bottom of the screen",
        ["G", "<end>"],
        Bottom
    ),
    command!(
        "half_down",
        Scroll,
        "Half a screen down",
        ["d", "<c-d>"],
        HalfDown
    ),
    command!(
        "half_up",
        Scroll,
        "Half a screen up",
        ["u", "<c-u>"],
        HalfUp
    ),
    command!(
        "page_down",
        Scroll,
        "A screen down",
        ["<c-f>", "<pagedown>"],
        PageDown
    ),
    command!(
        "page_up",
        Scroll,
        "A screen up",
        ["<c-b>", "<pageup>"],
        PageUp
    ),
    command!(
        "search_forward",
        Search,
        "Search forward",
        ["/"],
        SearchForward
    ),
    command!(
        "search_backward",
        Search,
        "Search backward",
        ["?"],
        SearchBackward
    ),
    command!("next_match", Search, "Next match", ["n"], NextMatch),
    command!("prev_match", Search, "Previous match", ["N"], PrevMatch),
    command!("visual", Select, "Select by character", ["v"], Visual),
    command!("visual_line", Select, "Select by line", ["V"], VisualLine),
    command!(
        "visual_block",
        Select,
        "Select a block",
        ["<c-v>"],
        VisualBlock
    ),
    command!("yank", Select, "Copy the selection", ["y"], Yank),
    command!("yank_line", Select, "Copy the line", ["yy"], YankLine),
    command!("hints", Other, "Open a link", ["f"], Hints),
    command!("hints_copy", Other, "Copy a link", ["F", "yf"], HintsCopy),
    command!(
        "set_mark",
        Other,
        "Set a mark (then a letter)",
        ["m"],
        SetMark
    ),
    command!(
        "jump_mark",
        Other,
        "Go to a mark (then a letter)",
        ["'"],
        JumpMark
    ),
    command!(
        "paste",
        Other,
        "Paste into the shell and leave",
        ["p"],
        Paste
    ),
    command!("help", Other, "Show the keys", ["<f1>", "g?"], Help),
    command!("cancel", Other, "Let go, then leave", ["<esc>"], Cancel),
    command!("leave", Other, "Leave at once", ["i"], Leave),
];
