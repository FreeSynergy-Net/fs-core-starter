//! The rows of the outcome value that need only the value crate: a `No` carries a reason code and nothing else.
//!
//! Pattern: Table of rows - one function per row.

use fs_core_value::{BasicValue as _, ObjectId, Outcome};

use crate::runner::rows::{Verdict, green, red};

/// A `No` carries a reason code word only: a sentence, a value of the asked object and a second colon are refused, a code word reads back as written.
pub fn reason_is_a_code() -> Verdict {
    let sentences = [
        "no:Not allowed, sorry",
        "no:not allowed",
        "no:the object 0193a5c0-7d3e-7000-8000-0000000000bb is archived",
        "no:a:b",
        "no:",
        "no",
    ];
    for text in sentences {
        if let Ok(outcome) = Outcome::parse(text) {
            return red(format!("`{text}` was read as {outcome:?}"));
        }
    }
    let long = format!("no:{}", "a".repeat(64));
    if Outcome::parse(&long).is_ok() {
        return red("a reason over 63 bytes was read".to_owned());
    }
    let Ok(code) = Outcome::parse("no:not-allowed") else {
        return red("`no:not-allowed` was refused".to_owned());
    };
    if code.text() != "no:not-allowed" || Outcome::from_bytes(&code.to_bytes()) != Ok(code.clone())
    {
        return red("the reason code did not read back as written".to_owned());
    }
    let Ok(id) = ObjectId::parse("0193a5c0-7d3e-7000-8000-0000000000bb") else {
        return red("the test id did not parse".to_owned());
    };
    if Outcome::parse(&format!("yes:{id}")).is_err() {
        return red("`yes:<id>` was refused".to_owned());
    }
    green(
        "a `No` reads only as `no:<kebab code>` (63 bytes at most): sentences, ids, a second colon and a missing code are refused; the code reads back as written in text and in bytes",
    )
}
