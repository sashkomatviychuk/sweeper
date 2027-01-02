//! The known apps and their safety groups

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Ord)]
pub enum SafetyGroup {
    Safe,
    Review,
}

impl SafetyGroup {
    pub fn label(self) -> &'static str {
        match self {
            SafetyGroup::Review => "Review first (may lose data or need a reinstall)",
            SafetyGroup::Safe => "Safe to clean (rebuilt automatically)",
        }
    }
}

pub struct KnownApp {
    pub alias: &'static str,
    pub group: SafetyGroup,
    pub paths: &'static [&'static str],
}

pub const KNOWN_APPS: &[KnownApp] = &[
    KnownApp {
        alias: "slack",
        group: SafetyGroup::Safe,
        paths: &[
            "Library/Application Support/Slack/Cache",
            "Library/Application Support/Slack/Code Cache",
        ],
    },
    KnownApp {
        alias: "spotify",
        group: SafetyGroup::Safe,
        paths: &["Library/Caches/com.spotify.client"],
    },
    KnownApp {
        alias: "chrome",
        group: SafetyGroup::Safe,
        paths: &["Library/Caches/Google/Chrome"],
    },
    KnownApp {
        alias: "npm",
        group: SafetyGroup::Safe,
        paths: &[".npm/_cacache"],
    },
    KnownApp {
        alias: "teams",
        group: SafetyGroup::Safe,
        paths: &["Library/Containers/com.microsoft.teams2/Data/Library/Caches"],
    },
    KnownApp {
        alias: "vscode",
        group: SafetyGroup::Safe,
        paths: &[
            "Library/Application Support/Code/Cache",
            "Library/Application Support/Code/CachedData",
            "Library/Application Support/Code/CachedExtensionVSIXs",
            "Library/Application Support/Code/logs",
        ],
    },
    KnownApp {
        alias: "yarn",
        group: SafetyGroup::Safe,
        paths: &["Library/Caches/Yarn"],
    },
    KnownApp {
        alias: "pip",
        group: SafetyGroup::Safe,
        paths: &["Library/Caches/pip"],
    },
    KnownApp {
        alias: "pip-tools",
        group: SafetyGroup::Safe,
        paths: &["Library/Caches/pip-tools"],
    },
    KnownApp {
        alias: "uv",
        group: SafetyGroup::Safe,
        paths: &[".cache/uv"],
    },
    KnownApp {
        alias: "homebrew",
        group: SafetyGroup::Safe,
        paths: &["Library/Caches/Homebrew"],
    },
    KnownApp {
        alias: "platformio",
        group: SafetyGroup::Safe,
        paths: &[".platformio/.cache"],
    },
    KnownApp {
        alias: "cypress",
        group: SafetyGroup::Review,
        paths: &["Library/Caches/Cypress"],
    },
    KnownApp {
        alias: "playwright",
        group: SafetyGroup::Review,
        paths: &["Library/Caches/ms-playwright"],
    },
    KnownApp {
        alias: "spotify-offline",
        group: SafetyGroup::Review,
        paths: &["Library/Application Support/Spotify/PersistentCache/Storage"],
    },
    KnownApp {
        alias: "ollama",
        group: SafetyGroup::Review,
        paths: &[".ollama"],
    },
    KnownApp {
        alias: "podman",
        group: SafetyGroup::Review,
        paths: &[".local/share/containers"],
    },
    KnownApp {
        alias: "docker",
        group: SafetyGroup::Review,
        paths: &["Library/Containers/com.docker.docker/Data/vms/0/data"],
    },
    KnownApp {
        alias: "vscode-extensions",
        group: SafetyGroup::Review,
        paths: &[".vscode/extensions"],
    },
];
