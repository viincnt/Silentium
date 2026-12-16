//! The Devicon logos a profile can wear, embedded in the binary. They come
//! from the `devicon` package (MIT, see `assets/icons/devicon/LICENSE`), in
//! their one-color variant, so GPUI can tint them like any other icon.

/// Where the logos are served: `devicon/<name>.svg`.
pub const PREFIX: &str = "devicon/";

macro_rules! devicons {
    ($($name:literal),* $(,)?) => {
        /// Every logo, by name, with its SVG.
        pub const DEVICONS: &[(&str, &[u8])] = &[
            $(($name, include_bytes!(concat!("../../../assets/icons/devicon/", $name, ".svg")))),*
        ];
    };
}

devicons![
    "amazonwebservices",
    "apple",
    "archlinux",
    "azure",
    "bash",
    "cloudflare",
    "debian",
    "docker",
    "elixir",
    "fedora",
    "git",
    "github",
    "gitlab",
    "go",
    "googlecloud",
    "haskell",
    "java",
    "javascript",
    "kotlin",
    "kubernetes",
    "linux",
    "lua",
    "mongodb",
    "neovim",
    "nixos",
    "nodejs",
    "php",
    "podman",
    "postgresql",
    "powershell",
    "python",
    "raspberrypi",
    "redis",
    "ruby",
    "rust",
    "sqlite",
    "swift",
    "terraform",
    "typescript",
    "ubuntu",
    "vim",
    "vscode",
    "windows11",
    "zsh",
];

/// The SVG served at `path`, when it is one of the logos.
pub fn load(path: &str) -> Option<&'static [u8]> {
    let name = path.strip_prefix(PREFIX)?.strip_suffix(".svg")?;
    DEVICONS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, bytes)| *bytes)
}
