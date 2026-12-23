use crate::settings::Settings;

const LAYOUT: &str = "\
[[section]]
title = \"Core\"
lecture = [
    { title = \"One\", branch = \"first\" },
    { title = \"Two\", branch = \"any/name\" },
]

[[section]]
title = \"More\"
lecture = [{ title = \"Three\", branch = \"third\" }]
";

#[test]
fn given_a_layout_when_a_branch_is_found_then_so_is_the_lecture_before() {
    // given
    let settings = Settings::parse(LAYOUT).unwrap();

    for (branch, title, before) in [
        ("first", "One", None),
        ("any/name", "Two", Some("first")),
        ("third", "Three", Some("any/name")),
    ] {
        // when
        let (previous, lecture) = settings.find(branch).unwrap();

        // then
        assert_eq!(lecture.title, title);
        assert_eq!(previous.map(|lecture| lecture.branch.as_str()), before);
    }
    assert!(settings.find("main").is_err());
}

#[test]
fn given_a_list_when_parsed_then_it_names_files_and_folders() {
    // given
    let text = "exclude = [\".claude/\", \"notes.md\", \"a/b.txt\"]\n";

    // when
    let settings = Settings::parse(text).unwrap();

    // then
    for path in [
        ".claude/skills/a.md",
        "notes.md",
        "docs/notes.md",
        "a/b.txt",
    ] {
        assert!(settings.is_excluded(path), "{path}");
        assert!(!settings.is_generated(path), "{path}");
    }
    for path in ["src/.claude/a.md", "b.txt", "c/a/b.txt"] {
        assert!(!settings.is_excluded(path), "{path}");
    }
}

#[test]
fn given_a_name_from_the_root_when_parsed_then_other_folders_keep_theirs() {
    // given
    let names = "[\"./Justfile\", \"./docs/\", \"./a/b.txt\"]";
    let text = format!("exclude = {names}\ngenerated = {names}\n");

    // when
    let settings = Settings::parse(&text).unwrap();

    // then
    for path in ["Justfile", "docs/a.md", "a/b.txt"] {
        assert!(settings.is_excluded(path), "{path}");
        assert!(settings.is_generated(path), "{path}");
    }
    for path in ["impl/rsf/Justfile", "impl/docs/a.md", "c/a/b.txt"] {
        assert!(!settings.is_excluded(path), "{path}");
        assert!(!settings.is_generated(path), "{path}");
    }
}

#[test]
fn given_a_bad_setting_when_parsed_then_it_is_refused() {
    // given
    let twice = LAYOUT.replace("third", "first");
    let texts = [
        "excluded = []",
        "exclude = \"a.txt\"",
        "[[section]]\nname = \"Core\"",
        "[[section]]\ntitle = \"Core\"\nlecture = [{ title = \"One\" }]",
        &twice,
    ];

    for text in texts {
        // when
        let result = Settings::parse(text);

        // then
        assert!(result.is_err(), "{text}");
    }
}
