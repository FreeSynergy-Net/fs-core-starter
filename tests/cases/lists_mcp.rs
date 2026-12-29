//! The MCP and workflow-step rows of the list group: an MCP tool call or a workflow step gives the same bytes as the command line, and the literal rows cover the MCP call.
//!
//! Pattern: Table of rows - one function per row, helpers shared with `lists.rs`.

use fs_core_command::encode;
use fs_core_value::CheckedName as _;

use crate::runner::lists::same;
use crate::runner::rows::{Verdict, green, red};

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
pub fn mcp_bytes(tool: &str, arguments: &str) -> Result<Vec<u8>, String> {
    let tools = mcp_tools()?;
    let command = fs_core_format_mcp::read_tool_call(tool, arguments, &tools)
        .map_err(|why| format!("{why:?}"))?;
    encode(&command).map_err(|why| format!("{why:?}"))
}

/// The bytes of one call step (TOML text), or why it was refused; a reference is never resolved here (the rows use none).
pub fn step_bytes(text: &str) -> Result<Vec<u8>, String> {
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
