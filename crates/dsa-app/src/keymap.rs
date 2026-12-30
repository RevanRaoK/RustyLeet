//! Application keybindings (spec §7.5).

use gpui_kit::KeyBinding;

gpui_kit::actions!(
    rustyleet,
    [
        ToggleQuickRef,
        ToggleSidebar,
        GoHub,
        GoTopics,
        GoLesson,
        GoSheet,
        GoMistakes,
        CloseOverlay,
        StepBackward,
        StepForward,
        TogglePlay,
        SplitLeft,
        SplitRight,
        SplitLeftLarge,
        SplitRightLarge,
        SplitHome,
        SplitEnd,
        HeatmapUp,
        HeatmapDown,
        HeatmapLeft,
        HeatmapRight,
    ]
);

pub const CONTEXT_LESSON: &str = "Lesson";
pub const CONTEXT_BUTTON: &str = "Button";
pub const CONTEXT_SPLIT_HANDLE: &str = "SplitHandle";
pub const CONTEXT_HEATMAP: &str = "Heatmap";

/// Lesson shortcuts stay off while a control inside the lesson is focused.
const LESSON_KEY_CONTEXT: &str = "Lesson && !Button";

const K_QUICK_REF: &str = if cfg!(target_os = "macos") {
    "cmd-/"
} else {
    "ctrl-/"
};
const K_SIDEBAR: &str = if cfg!(target_os = "macos") {
    "cmd-b"
} else {
    "ctrl-b"
};
const K_HUB: &str = if cfg!(target_os = "macos") {
    "cmd-1"
} else {
    "ctrl-1"
};
const K_TOPICS: &str = if cfg!(target_os = "macos") {
    "cmd-2"
} else {
    "ctrl-2"
};
const K_LESSON: &str = if cfg!(target_os = "macos") {
    "cmd-3"
} else {
    "ctrl-3"
};
const K_SHEET: &str = if cfg!(target_os = "macos") {
    "cmd-4"
} else {
    "ctrl-4"
};
const K_MISTAKES: &str = if cfg!(target_os = "macos") {
    "cmd-5"
} else {
    "ctrl-5"
};

// GPUI's `secondary-` alias needs an App to resolve the OS; `KeyBinding::new`
// is static, so pick the equivalent cmd/ctrl spelling at compile time.
pub fn app_bindings() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new(K_QUICK_REF, ToggleQuickRef, None),
        KeyBinding::new(K_SIDEBAR, ToggleSidebar, None),
        KeyBinding::new(K_HUB, GoHub, None),
        KeyBinding::new(K_TOPICS, GoTopics, None),
        KeyBinding::new(K_LESSON, GoLesson, None),
        KeyBinding::new(K_SHEET, GoSheet, None),
        KeyBinding::new(K_MISTAKES, GoMistakes, None),
        KeyBinding::new("escape", CloseOverlay, None),
        KeyBinding::new("left", StepBackward, Some(LESSON_KEY_CONTEXT)),
        KeyBinding::new("right", StepForward, Some(LESSON_KEY_CONTEXT)),
        KeyBinding::new("space", TogglePlay, Some(LESSON_KEY_CONTEXT)),
        KeyBinding::new("left", SplitLeft, Some(CONTEXT_SPLIT_HANDLE)),
        KeyBinding::new("right", SplitRight, Some(CONTEXT_SPLIT_HANDLE)),
        KeyBinding::new("shift-left", SplitLeftLarge, Some(CONTEXT_SPLIT_HANDLE)),
        KeyBinding::new("shift-right", SplitRightLarge, Some(CONTEXT_SPLIT_HANDLE)),
        KeyBinding::new("home", SplitHome, Some(CONTEXT_SPLIT_HANDLE)),
        KeyBinding::new("end", SplitEnd, Some(CONTEXT_SPLIT_HANDLE)),
        KeyBinding::new("up", HeatmapUp, Some(CONTEXT_HEATMAP)),
        KeyBinding::new("down", HeatmapDown, Some(CONTEXT_HEATMAP)),
        KeyBinding::new("left", HeatmapLeft, Some(CONTEXT_HEATMAP)),
        KeyBinding::new("right", HeatmapRight, Some(CONTEXT_HEATMAP)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn action_short_name(binding: &KeyBinding) -> &'static str {
        binding
            .action()
            .name()
            .rsplit("::")
            .next()
            .unwrap_or(binding.action().name())
    }

    fn key_signature(binding: &KeyBinding) -> String {
        binding
            .keystrokes()
            .iter()
            .map(|k| {
                let m = k.modifiers();
                format!(
                    "{}{}{}{}{}:{}",
                    if m.control { "ctrl " } else { "" },
                    if m.alt { "alt " } else { "" },
                    if m.shift { "shift " } else { "" },
                    if m.platform { "cmd " } else { "" },
                    if m.function { "fn " } else { "" },
                    k.key()
                )
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn context_of(binding: &KeyBinding) -> Option<String> {
        binding.predicate().map(|p| p.to_string())
    }

    fn key_of(binding: &KeyBinding) -> &str {
        binding.keystrokes()[0].key()
    }

    fn has_secondary_modifier(binding: &KeyBinding) -> bool {
        let m = binding.keystrokes()[0].modifiers();
        if cfg!(target_os = "macos") {
            m.platform && !m.control
        } else {
            m.control && !m.platform
        }
    }

    #[test]
    fn app_bindings_cover_spec_chords_and_contexts() {
        let bindings = app_bindings();
        assert_eq!(bindings.len(), 21);

        let find = |name: &str, context: Option<&str>| -> Vec<&KeyBinding> {
            bindings
                .iter()
                .filter(|b| action_short_name(b) == name && context_of(b).as_deref() == context)
                .collect()
        };

        let global = [
            ("ToggleQuickRef", "/"),
            ("ToggleSidebar", "b"),
            ("GoHub", "1"),
            ("GoTopics", "2"),
            ("GoLesson", "3"),
            ("GoSheet", "4"),
            ("GoMistakes", "5"),
        ];
        for (action, key) in global {
            let found = find(action, None);
            assert_eq!(found.len(), 1, "{action} should be bound once globally");
            assert_eq!(key_of(found[0]), key);
            assert!(
                has_secondary_modifier(found[0]),
                "{action} needs secondary modifier"
            );
        }

        let close = find("CloseOverlay", None);
        assert_eq!(close.len(), 1);
        assert_eq!(key_of(close[0]), "escape");
        let m = close[0].keystrokes()[0].modifiers();
        assert!(!m.control && !m.platform && !m.alt && !m.shift);

        let lesson = find("StepBackward", Some(LESSON_KEY_CONTEXT));
        assert_eq!(lesson.len(), 1);
        assert_eq!(key_of(lesson[0]), "left");
        let lesson = find("StepForward", Some(LESSON_KEY_CONTEXT));
        assert_eq!(lesson.len(), 1);
        assert_eq!(key_of(lesson[0]), "right");
        let lesson = find("TogglePlay", Some(LESSON_KEY_CONTEXT));
        assert_eq!(lesson.len(), 1);
        assert_eq!(key_of(lesson[0]), "space");
        assert!(
            CONTEXT_BUTTON == "Button",
            "Button context keeps lesson shortcuts off focused controls"
        );

        for (action, key, shift) in [
            ("SplitLeft", "left", false),
            ("SplitRight", "right", false),
            ("SplitLeftLarge", "left", true),
            ("SplitRightLarge", "right", true),
            ("SplitHome", "home", false),
            ("SplitEnd", "end", false),
        ] {
            let found = find(action, Some(CONTEXT_SPLIT_HANDLE));
            assert_eq!(found.len(), 1, "{action} should be bound in SplitHandle");
            assert_eq!(key_of(found[0]), key);
            assert_eq!(found[0].keystrokes()[0].modifiers().shift, shift);
        }

        for (action, key) in [
            ("HeatmapUp", "up"),
            ("HeatmapDown", "down"),
            ("HeatmapLeft", "left"),
            ("HeatmapRight", "right"),
        ] {
            let found = find(action, Some(CONTEXT_HEATMAP));
            assert_eq!(found.len(), 1, "{action} should be bound in Heatmap");
            assert_eq!(key_of(found[0]), key);
        }
    }

    #[test]
    fn app_bindings_pairs_are_distinct_and_have_no_settings_action() {
        let bindings = app_bindings();
        let mut seen = HashSet::new();
        for binding in &bindings {
            let pair = (key_signature(binding), context_of(binding));
            assert!(seen.insert(pair), "duplicate binding: {:?}", binding);
            let name = binding.action().name().to_ascii_lowercase();
            assert!(
                !name.contains("settings"),
                "no Settings action in v1: {name}"
            );
        }
    }
}
