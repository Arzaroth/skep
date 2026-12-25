use std::fs;

use clap::CommandFactory;
use skep::cli::Cli;

const PAGES: [&str; 7] = [
    "README.md",
    "skills/skep/SKILL.md",
    "brain/features/run.md",
    "brain/features/fits.md",
    "brain/features/hub.md",
    "brain/features/storage.md",
    "brain/features/remote.md",
];

fn commands(text: &str) -> Vec<String> {
    let mut fenced = false;
    let mut found = Vec::new();
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        } else if fenced {
            found.extend(line.find("skep ").map(|at| line[at..].to_owned()));
        } else {
            let spans = line.split('`').skip(1).step_by(2);
            found.extend(spans.filter_map(|span| Some(span[span.find("skep ")?..].to_owned())));
        }
    }
    let installs =
        |command: &str| command.starts_with("skep -s ") || command.starts_with("skep -g");
    found.retain(|command| !installs(command) && !command.contains(": "));
    found
}

fn mistake(command: &str) -> Option<String> {
    let mine = command.split(" -- ").next().unwrap_or_default();
    let mut words = mine.split_whitespace().skip(1);
    let cli = Cli::command();
    let name = words.next()?;
    let Some(mut action) = cli.find_subcommand(name) else {
        let known = cli.get_arguments().any(|option| {
            option
                .get_long()
                .is_some_and(|long| name == format!("--{long}"))
        });
        return (!known).then(|| format!("no `{name}` in `{command}`"));
    };
    for name in words.clone() {
        if !action.has_subcommands() {
            break;
        }
        let Some(inner) = action.find_subcommand(name) else {
            return Some(format!("no `{name}` in `{command}`"));
        };
        action = inner;
    }
    words
        .filter_map(|word| word.strip_prefix("--"))
        .map(|word| word.split('=').next().unwrap_or_default())
        .find(|word| {
            !action
                .get_arguments()
                .any(|known| known.get_long() == Some(word))
        })
        .map(|word| format!("no `--{word}` in `{command}`"))
}

#[test]
fn every_command_in_the_docs_exists() {
    let mut seen = 0;
    for page in PAGES {
        let text = fs::read_to_string(format!("{}/{page}", env!("CARGO_MANIFEST_DIR"))).unwrap();
        for command in commands(&text) {
            seen += 1;
            assert_eq!(mistake(&command), None, "{page}");
        }
    }
    assert!(seen > 30, "only {seen} commands found");
}

#[test]
fn a_command_that_is_gone_is_noticed() {
    let gone = commands("Use `skep nap` or `skep hub nap` or `skep run --rma 1G -- make --all`.\n");
    let mistakes: Vec<_> = gone.iter().filter_map(|command| mistake(command)).collect();
    assert_eq!(
        mistakes,
        [
            "no `nap` in `skep nap`",
            "no `nap` in `skep hub nap`",
            "no `--rma` in `skep run --rma 1G -- make --all`"
        ]
    );
}
