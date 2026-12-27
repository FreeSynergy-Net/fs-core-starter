//! The language rows: the person's language object reaches the clock texts, and a text that carries several languages says which one it shows.
//!
//! The window follows the language object through `LanguageWindow` and `Follower` of `fs-core-object-text` (the live view of the object host's
//! `me` object); the texts are text objects (`Mf2Texts`, one id holds every language). The clock window of the compositor draws the same texts
//! through its `Views` port in C11's rows (w1-w5, repo clock-language); this file proves the language path without the compositor, so the
//! compositor crates stay free of the object text crate.
//!
//! Pattern: Table of rows - one function per row.

use fs_core_object_text::{
    Args, Follower, LanguageChoice, LanguageOwner, LanguageWindow, TextId, Told, Translated, Words,
};
use fs_core_object_text_icu::{Mf2Texts, Source};
use fs_core_registry::live::{Applied, Owner, Revision};
use fs_object_language_tag::Language;

use crate::runner::rows::{Verdict, green, red};

const SOURCES: &[Source] = &[
    Source {
        language: "en",
        text: "clock.title = Clock\nclock.date = It is {$time} on {$day}\n",
    },
    Source {
        language: "de",
        text: "clock.title = Uhr\nclock.date = Es ist {$time} Uhr am {$day}\n",
    },
];

fn host() -> Owner {
    Owner::new("fs-object-host")
}

fn choice(tag: &str) -> Result<LanguageChoice, String> {
    let language = Language::parse(tag).map_err(|why| format!("{tag}: {why:?}"))?;
    Ok(LanguageChoice::new(language, "auto"))
}

/// The two texts of the clock as the window shows them now: (title, date line with the instant 12:30 on 27.12.).
fn shown(follower: &Follower<Mf2Texts>, window: &LanguageWindow, now: u64) -> (String, String) {
    let texts = follower.current(window, now);
    let title = texts.say(&TextId::new("clock.title"), &Args::new());
    let args = Args::new().text("time", "12:30").text("day", "27.12.");
    let date = texts.say(&TextId::new("clock.date"), &args);
    (title.text().to_owned(), date.text().to_owned())
}

/// A language change of the owner shows in the next read, the instant stays, and a window that heard nothing shows English.
pub fn clock_language() -> Verdict {
    let window = LanguageWindow::new(host(), None);
    let follower = Follower::new(|language: &Language| Mf2Texts::new(SOURCES, language));
    if !window.needs_snapshot() {
        return red("a window that heard nothing must ask for a snapshot".to_owned());
    }
    let (title, _) = shown(&follower, &window, 0);
    if title != "Clock" {
        return red(format!(
            "a window that heard nothing shows {title:?}, wanted English"
        ));
    }
    let (first, second) = match (choice("en"), choice("de")) {
        (Ok(first), Ok(second)) => (first, second),
        (Err(why), _) | (_, Err(why)) => return red(why),
    };
    let mut owner = LanguageOwner::new(first, Revision(1));
    if window.apply(&host(), owner.snapshot(), 0) != Applied::Accepted {
        return red("the snapshot of the owner was not accepted".to_owned());
    }
    let before = shown(&follower, &window, 0);
    let Ok(Some(update)) = owner.change(second, Revision(2)) else {
        return red("the owner made no update for the change".to_owned());
    };
    if window.apply(&host(), update, 5) != Applied::Accepted {
        return red("the language change was not accepted".to_owned());
    }
    let after = shown(&follower, &window, 5);
    if before != ("Clock".to_owned(), "It is 12:30 on 27.12.".to_owned()) {
        return red(format!("before the change the window shows {before:?}"));
    }
    if after != ("Uhr".to_owned(), "Es ist 12:30 Uhr am 27.12.".to_owned()) {
        return red(format!("after the change the window shows {after:?}"));
    }
    green(
        "one change of the language object shows both clock texts in the new language at the next read, the instant stays; the compositor draw of the same views is C11's rows w1-w5",
    )
}

/// The language object and the clock texts as one path, and a value with several languages that tells the fallback.
pub fn case3_language() -> Verdict {
    if let Verdict::Red(why) = clock_language() {
        return Verdict::Red(why);
    }
    let mut title = Translated::new();
    let (en, de) = match (Language::parse("en"), Language::parse("de")) {
        (Ok(en), Ok(de)) => (en, de),
        _ => return red("a tag did not parse".to_owned()),
    };
    if title.insert(en, "Clock".to_owned()).is_err()
        || title.insert(de.clone(), "Uhr".to_owned()).is_err()
    {
        return red("the title did not take its languages".to_owned());
    }
    let Ok(austria) = Language::parse("de-AT") else {
        return red("a tag did not parse".to_owned());
    };
    let Ok(french) = Language::parse("fr") else {
        return red("a tag did not parse".to_owned());
    };
    let exact = matches!(title.resolve(&de), Told::Exact(value) if value == "Uhr");
    let wider = matches!(title.resolve(&austria), Told::Fallback { used, value } if used.as_str() == "de" && value == "Uhr");
    let english = matches!(title.resolve(&french), Told::Fallback { used, value } if used.as_str() == "en" && value == "Clock");
    if exact && wider && english {
        green(
            "the language object drives the clock texts, and a text with several languages answers exact, wider form or English and says which",
        )
    } else {
        red(format!(
            "resolve: exact {exact}, wider {wider}, english {english}"
        ))
    }
}
