//! What the case runner lists for a test harness: a row that is green is a plain runnable test, a row that is red is listed only in the
//! ignored set, so nextest reports it as skipped and never as passed.
//!
//! Pattern: Table of rows - the self-test row proves the rule on a green and a red row.

use crate::runner::install::Install;
use crate::runner::rows::{Row, Verdict, green, red};

/// The ids a `--list` prints: every selected row, or with `ignored` only the red ones.
pub fn listed<'a>(verdicts: &[(&'a str, &Verdict)], ignored: bool) -> Vec<&'a str> {
    verdicts
        .iter()
        .filter(|(_, verdict)| !ignored || matches!(verdict, Verdict::Red(_)))
        .map(|(id, _)| *id)
        .collect()
}

/// The rows of the group.
pub const ROWS: [Row; 1] = [Row {
    id: "runner-red-row-listed-only-as-ignored",
    check: |_: &Install| {
        let passing = green("wired");
        let failing = red("not wired".to_owned());
        let verdicts = [("passing", &passing), ("failing", &failing)];
        let all = listed(&verdicts, false);
        let ignored = listed(&verdicts, true);
        if all == ["passing", "failing"] && ignored == ["failing"] {
            green(
                "a red row is listed only in the ignored set, so nextest never reports it as passed",
            )
        } else {
            red(format!(
                "the listing is wrong: all {all:?}, ignored {ignored:?}"
            ))
        }
    },
}];
