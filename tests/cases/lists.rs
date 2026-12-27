//! The rows of the list parameters: the same target text with a list is read by the command line, the markdown link and the `<fs-object>` into
//! the same `Command` bytes, and what must be refused is refused in each of them.
//!
//! The notations that hold a list but are not built (the workflow step: C12; the MCP call: C10; the program file has no parameter site by ruling) are named in the verdict of the rows that list them, so a row with such a clause stays red and says which clause.
//!
//! Pattern: Table of rows - one function per row, helpers shared.

use std::ffi::OsStr;

use fs_core_command::{Command, Mode, Param, decode, encode};
use fs_core_format_target::{parse, render};
use fs_core_starter::Request;
use fs_core_value::CheckedName as _;

use crate::runner::notations::{html_command, markdown_command};
use crate::runner::rows::{Verdict, green, red};
use crate::runner::support::arguments;

/// The text notations that exist: the command line, the markdown link and the `<fs-object>`.
const NOTATIONS: [&str; 3] = ["command line", "markdown", "html"];

/// What each text notation makes of one target text (an act): the bytes, or the reason it refused.
fn read_all(text: &str) -> [Result<Vec<u8>, String>; 3] {
    let line = Request::parse(OsStr::new("fs-core-starter"), &arguments(&["--act", text]))
        .map_err(|why| format!("{why:?}"))
        .and_then(|request| encode(request.command()).map_err(|why| format!("{why:?}")));
    let bytes = |command: Result<Command, String>| {
        command.and_then(|command| encode(&command).map_err(|why| format!("{why:?}")))
    };
    [
        line,
        bytes(markdown_command(text, Mode::Act)),
        bytes(html_command(text, Mode::Act)),
    ]
}

/// The bytes of a text that every notation must read, all equal; or the red verdict.
fn same(text: &str) -> Result<Vec<u8>, Verdict> {
    let [line, markdown, html] = read_all(text);
    let line = line.map_err(|why| red(format!("command line refused `{text}`: {why}")))?;
    for (name, other) in [("markdown", markdown), ("html", html)] {
        match other {
            Ok(bytes) if bytes == line => {}
            Ok(_) => return Err(red(format!("{name} gives other bytes for `{text}`"))),
            Err(why) => return Err(red(format!("{name} refused `{text}`: {why}"))),
        }
    }
    Ok(line)
}

/// A text that every notation must refuse: the reasons, or the red verdict naming the notation that took it.
fn refused(text: &str) -> Result<Vec<String>, Verdict> {
    let all = read_all(text);
    let mut reasons = Vec::new();
    for (name, one) in NOTATIONS.iter().zip(all) {
        match one {
            Ok(_) => return Err(red(format!("{name} took `{text}`"))),
            Err(why) => reasons.push(why),
        }
    }
    Ok(reasons)
}

fn params_of(bytes: &[u8]) -> Result<Vec<(String, Param)>, Verdict> {
    let command = decode(bytes).map_err(|why| red(format!("the bytes do not decode: {why:?}")))?;
    Ok(command
        .params()
        .iter()
        .map(|(name, value)| (name.as_str().to_owned(), value.clone()))
        .collect())
}

/// One item: the three text notations give the same bytes and they decode to a list of one item. The program file has no parameter site.
pub fn one_item_bytes() -> Verdict {
    let bytes = match same("fs:tasks.sync?programs.item=a") {
        Ok(bytes) => bytes,
        Err(red) => return red,
    };
    let params = match params_of(&bytes) {
        Ok(params) => params,
        Err(red) => return red,
    };
    let [(name, Param::List(list))] = params.as_slice() else {
        return red("the bytes do not hold one list parameter".to_owned());
    };
    if name != "programs" || list.items().len() != 1 {
        return red(format!("the list is not `programs` with one item: {name}"));
    }
    green(
        "the command line, the markdown link and the `<fs-object>` give the same bytes for one item, and they decode to a list of one item; the program file has no parameter site by ruling of 27.12.",
    )
}

/// Two orders are two values in every text notation, and one order is the same twice.
pub fn order_kept() -> Verdict {
    let one = same("fs:tasks.sync?p.item=a&p.item=b");
    let again = same("fs:tasks.sync?p.item=a&p.item=b");
    let two = same("fs:tasks.sync?p.item=b&p.item=a");
    match (one, again, two) {
        (Ok(one), Ok(again), Ok(two)) if one == again && one != two => green(
            "command line, markdown and html: the items a,b and b,a give two byte strings, and each order gives the same bytes twice",
        ),
        (Ok(_), Ok(_), Ok(_)) => {
            red("the two orders gave the same bytes, or one order two byte strings".to_owned())
        }
        (Err(red), _, _) | (_, Err(red), _) | (_, _, Err(red)) => red,
    }
}

/// The empty list is one empty marker, differs from no parameter, and an empty item next to items is refused. The TOML form is the workflow step, the JSON form the MCP call.
pub fn empty_vs_absent() -> Verdict {
    let empty = match same("fs:tasks.sync?programs.item=") {
        Ok(bytes) => bytes,
        Err(red) => return red,
    };
    let absent = match same("fs:tasks.sync") {
        Ok(bytes) => bytes,
        Err(red) => return red,
    };
    if empty == absent {
        return red("the empty list gives the bytes of no parameter".to_owned());
    }
    for text in [
        "fs:tasks.sync?p.item=a&p.item=",
        "fs:tasks.sync?p.item=&p.item=a",
    ] {
        if let Err(red) = refused(text) {
            return red;
        }
    }
    // The TOML clause (the workflow step): `programs = []` is the empty marker, `[""]` is refused, and no `programs` differs from `[]`.
    match step_bytes("call = \"sync:1@tasks\"\n[with]\nprograms = []\n") {
        Ok(bytes) if bytes == empty => {}
        Ok(_) => {
            return red(
                "`programs = []` gives other bytes than the empty marker of the command line"
                    .to_owned(),
            );
        }
        Err(why) => return red(format!("`programs = []` was refused: {why}")),
    }
    match step_bytes("call = \"sync:1@tasks\"\n") {
        Ok(bytes) if bytes == absent => {}
        Ok(_) => {
            return red("a step without `programs` gives other bytes than no parameter".to_owned());
        }
        Err(why) => return red(format!("a step without `programs` was refused: {why}")),
    }
    for text in [
        "call = \"sync:1@tasks\"\n[with]\nprograms = [\"a\", \"\"]\n",
        "call = \"sync:1@tasks\"\n[with]\nprograms = [\"\", \"a\"]\n",
    ] {
        if step_bytes(text).is_ok() {
            return red("an empty item next to items was taken in the workflow step".to_owned());
        }
    }
    // The JSON clause (the MCP call): `{"programs":[]}` is the empty marker and an empty item is refused.
    match mcp_bytes("tasks-sync", r#"{"programs":[]}"#) {
        Ok(bytes) if bytes == empty => {}
        Ok(_) => {
            return red("`[]` of the MCP call gives other bytes than the empty marker".to_owned());
        }
        Err(why) => return red(format!("`[]` of the MCP call was refused: {why}")),
    }
    if mcp_bytes("tasks-sync", r#"{"programs":["a",""]}"#).is_ok() {
        return red("an empty item next to items was taken in the MCP call".to_owned());
    }
    green(
        "the empty list is one empty marker and differs from no parameter in the command line, the markdown link, the `<fs-object>`, the workflow step (`programs = []`) and the MCP call (`[]`); an empty item next to items is refused in each",
    )
}

/// An over-limit list is refused and never cut; a list that fits the Command but not the link is refused in the text notations.
pub fn limits() -> Verdict {
    let many = (0..300)
        .map(|n| format!("p.item={n}"))
        .collect::<Vec<_>>()
        .join("&");
    let long = format!("p.item={}", "x".repeat(300));
    let wide = (0..100)
        .map(|n| format!("p.item={n:030}"))
        .collect::<Vec<_>>()
        .join("&");
    for (what, text) in [
        ("300 items", many),
        ("an item of 300 bytes", long),
        ("100 items of 30 bytes", wide),
    ] {
        if let Err(red) = refused(&format!("fs:tasks.sync?{text}")) {
            return red;
        }
        let _ = what;
    }
    green(
        "command line, markdown and html refuse a list of 300 items, an item of 300 bytes and 100 items of 30 bytes (fits the Command, not the 2 KiB text); none is cut",
    )
}

/// A name given as a text and as a list is refused, in either order.
pub fn kind_mixed() -> Verdict {
    for text in ["fs:tasks.sync?p=a&p.item=b", "fs:tasks.sync?p.item=b&p=a"] {
        if let Err(red) = refused(text) {
            return red;
        }
    }
    green(
        "command line, markdown and html refuse a name given as a text and as a list, in both orders",
    )
}

/// Text to Command to text is stable: the target text of a list is written back as it was read.
pub fn one_write_form() -> Verdict {
    for text in [
        "fs:tasks.sync?programs.item=a",
        "fs:tasks.sync?programs.item=a&programs.item=b&since=3",
        "fs:tasks.sync?programs.item=",
    ] {
        let (target, params) = match parse(text) {
            Ok(parsed) => parsed,
            Err(why) => return red(format!("`{text}` was refused: {why:?}")),
        };
        match render(&target, &params) {
            Ok(back) if back == text => {}
            Ok(back) => return red(format!("`{text}` was written back as `{back}`")),
            Err(why) => return red(format!("`{text}` could not be written: {why:?}")),
        }
    }
    green(
        "the target text of a list (one item, many items with a text parameter, the empty marker) is written back exactly as it was read",
    )
}

/// A parameter value that looks like a context reference is a plain text everywhere: the command line, the markdown link and the `<fs-object>`
/// give the same bytes, the parameter decodes to `Param::Text` with the text as written, and the workflow step reader keeps it as a literal.
/// The MCP call (C10) is open; the program file has no parameter site by ruling.
pub fn not_sniffed() -> Verdict {
    for text in [".input.x", ".subject", ".step.first.id"] {
        let bytes = match same(&format!("fs:tasks.new-task?title={text}")) {
            Ok(bytes) => bytes,
            Err(red) => return red,
        };
        let params = match params_of(&bytes) {
            Ok(params) => params,
            Err(red) => return red,
        };
        match params.as_slice() {
            [(name, Param::Text(value))] if name == "title" && value == text => {}
            other => return red(format!("`{text}` did not stay a literal text: {other:?}")),
        }
        match fs_workflow_runner::source_from_columns(Some(text), None) {
            Ok(fs_workflow_runner::SourceRow::Literal(kept)) if kept == text => {}
            other => {
                return red(format!(
                    "the step reader did not keep `{text}` literal: {other:?}"
                ));
            }
        }
        match mcp_bytes("tasks-new-task", &format!("{{\"title\":\"{text}\"}}")) {
            Ok(mcp) if mcp == bytes => {}
            Ok(_) => {
                return red(format!(
                    "the MCP call made `{text}` something else than the text"
                ));
            }
            Err(why) => return red(format!("the MCP call refused the literal `{text}`: {why}")),
        }
    }
    green(
        "a literal `.input.x`, `.subject` and `.step.first.id` stay plain text, with the same bytes, in the command line, the markdown link, the `<fs-object>` and the MCP call, and the step reader keeps them literal (the program file has no parameter site by ruling)",
    )
}

/// The tools an MCP host lists for the rows: the words of the target texts above.
fn mcp_tools() -> Result<fs_core_format_mcp::Tools, String> {
    let word = |module: &str, word: &str| -> Result<_, String> {
        Ok((
            fs_core_value::ModuleName::parse(module).map_err(|why| format!("{why:?}"))?,
            fs_core_value::CommandWord::parse(word).map_err(|why| format!("{why:?}"))?,
        ))
    };
    fs_core_format_mcp::Tools::new(vec![word("tasks", "sync")?, word("tasks", "new-task")?])
        .map_err(|why| format!("{why:?}"))
}

/// The bytes of an MCP tool call, or why it was refused.
fn mcp_bytes(tool: &str, arguments: &str) -> Result<Vec<u8>, String> {
    let tools = mcp_tools()?;
    let command = fs_core_format_mcp::read_tool_call(tool, arguments, &tools)
        .map_err(|why| format!("{why:?}"))?;
    encode(&command).map_err(|why| format!("{why:?}"))
}

/// The bytes of one call step (TOML text), or why it was refused; a reference is never resolved here (the rows use none).
fn step_bytes(text: &str) -> Result<Vec<u8>, String> {
    let step = fs_core_format_workflow::read_call_step(text).map_err(|why| format!("{why}"))?;
    let command = step.command(|_| None).map_err(|why| format!("{why}"))?;
    encode(&command).map_err(|why| format!("{why:?}"))
}

/// A step of a workflow gives the same bytes as the command line for the same word and texts, and a call that is no `function:version@namespace`
/// is refused.
pub fn workflow_step() -> Verdict {
    let line = match same("fs:tasks.new-task?title=x") {
        Ok(bytes) => bytes,
        Err(red) => return red,
    };
    match step_bytes("call = \"new-task:1@tasks\"\n[with]\ntitle = \"x\"\n") {
        Ok(bytes) if bytes == line => {}
        Ok(_) => return red("the workflow step gave other bytes than the command line".to_owned()),
        Err(why) => return red(format!("the workflow step was refused: {why}")),
    }
    for call in ["new-task@tasks", "New-Task:1@tasks", "new-task:1@Tasks"] {
        if step_bytes(&format!("call = \"{call}\"\n")).is_ok() {
            return red(format!(
                "a call that is no word, version and module was taken: {call}"
            ));
        }
    }
    green(
        "a workflow step with literal arguments gives the same bytes as the command line; a call that is no function:version@namespace is refused. The case of a context reference under a fixed context is the run's row (context-ref rows)",
    )
}

/// A workflow step list gives the same bytes as the command line, and a non-text item is refused.
pub fn list_workflow_step() -> Verdict {
    let line = match same("fs:tasks.sync?programs.item=a&programs.item=b&since=3") {
        Ok(bytes) => bytes,
        Err(red) => return red,
    };
    match step_bytes("call = \"sync:1@tasks\"\n[with]\nprograms = [\"a\", \"b\"]\nsince = \"3\"\n")
    {
        Ok(bytes) if bytes == line => {}
        Ok(_) => return red("the workflow list gave other bytes than the command line".to_owned()),
        Err(why) => return red(format!("the workflow list was refused: {why}")),
    }
    for item in ["1", "true", "[\"a\"]", "{ x = \"a\" }"] {
        let text = format!("call = \"sync:1@tasks\"\n[with]\nprograms = [{item}]\n");
        if step_bytes(&text).is_ok() {
            return red(format!("a non-text item was taken: {item}"));
        }
    }
    green(
        "a workflow step list gives the same bytes as the command line, and a number, a bool, a list or a table as an item is refused",
    )
}

/// An MCP tool call gives the same bytes as the command line for the same word and texts, and an unlisted tool is refused.
pub fn mcp_call() -> Verdict {
    let line = match same("fs:tasks.new-task?title=x") {
        Ok(bytes) => bytes,
        Err(red) => return red,
    };
    match mcp_bytes("tasks-new-task", r#"{"title":"x"}"#) {
        Ok(bytes) if bytes == line => {}
        Ok(_) => return red("the MCP call gave other bytes than the command line".to_owned()),
        Err(why) => return red(format!("the MCP call was refused: {why}")),
    }
    if mcp_bytes("tasks-unlisted", "{}").is_ok() {
        return red("an unlisted tool was taken".to_owned());
    }
    green(
        "an MCP tool call of a listed word gives the same bytes as the command line, and an unlisted tool is refused",
    )
}

/// An MCP list argument gives the same bytes as the command line, and a non-text item is refused.
pub fn list_mcp_call() -> Verdict {
    let line = match same("fs:tasks.sync?programs.item=a&programs.item=b&since=3") {
        Ok(bytes) => bytes,
        Err(red) => return red,
    };
    match mcp_bytes("tasks-sync", r#"{"programs":["a","b"],"since":"3"}"#) {
        Ok(bytes) if bytes == line => {}
        Ok(_) => return red("the MCP list gave other bytes than the command line".to_owned()),
        Err(why) => return red(format!("the MCP list was refused: {why}")),
    }
    for arguments in [
        r#"{"programs":[1]}"#,
        r#"{"programs":[["a"]]}"#,
        r#"{"programs":[null]}"#,
    ] {
        if mcp_bytes("tasks-sync", arguments).is_ok() {
            return red(format!("a non-text item was taken: {arguments}"));
        }
    }
    green(
        "an MCP list gives the same bytes as the command line, and a number, a list or a null as an item is refused",
    )
}
