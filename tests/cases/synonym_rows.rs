//! The row of the standards' names: a name of a standard (`createItem`, any case) gives the canonical word and the same bytes in every surface.
//!
//! The command line, the markdown link and the `<fs-object>` read the word through the target text; the workflow step through its call text;
//! the MCP call names a tool, which is a listed word. The program file has no command word of its own to name.
//!
//! Pattern: Table of rows - one function per row, helpers shared with `lists.rs` and `lists_mcp.rs`.

use fs_core_command::encode;
use fs_core_value::CheckedName as _;

use crate::runner::lists::same;
use crate::runner::lists_mcp::step_bytes;
use crate::runner::rows::{Verdict, green, red};

/// The bytes of an MCP tool call of the listed word `tasks.create`, or why it was refused.
fn mcp_create(tool: &str) -> Result<Vec<u8>, String> {
    let (Ok(module), Ok(word)) = (
        fs_core_value::ModuleName::parse("tasks"),
        fs_core_value::CommandWord::parse("create"),
    ) else {
        return Err("a name did not parse".to_owned());
    };
    let tools =
        fs_core_format_mcp::Tools::new(vec![(module, word)]).map_err(|why| format!("{why:?}"))?;
    let command = fs_core_format_mcp::read_tool_call(tool, r#"{"title":"x"}"#, &tools)
        .map_err(|why| format!("{why:?}"))?;
    encode(&command).map_err(|why| format!("{why:?}"))
}

/// A standard's name gives the canonical word and the same bytes in the command line, the markdown link, the `<fs-object>`, the workflow step and
/// the MCP call.
pub fn synonym_names() -> Verdict {
    let canonical = match same("fs:tasks.create?title=x") {
        Ok(bytes) => bytes,
        Err(red) => return red,
    };
    for text in [
        "fs:tasks.createItem?title=x",
        "fs:tasks.CREATEITEM?title=x",
        "fs:tasks.createitem?title=x",
    ] {
        match same(text) {
            Ok(bytes) if bytes == canonical => {}
            Ok(_) => {
                return red(format!(
                    "`{text}` gives other bytes than the canonical word"
                ));
            }
            Err(red) => return red,
        }
    }
    match step_bytes("call = \"createItem:1@tasks\"\n[with]\ntitle = \"x\"\n") {
        Ok(bytes) if bytes == canonical => {}
        Ok(_) => return red("the workflow step with createItem gives other bytes".to_owned()),
        Err(why) => {
            return red(format!(
                "the workflow step with createItem was refused: {why}"
            ));
        }
    }
    let mut missing = Vec::new();
    match mcp_create("tasks-create") {
        Ok(bytes) if bytes == canonical => {}
        other => {
            return red(format!(
                "the MCP call of the canonical word is wrong: {other:?}"
            ));
        }
    }
    if mcp_create("tasks-createItem").is_err() {
        missing.push("the MCP call (a tool name is a listed word and takes no standard's name)");
    }
    if missing.is_empty() {
        green(
            "createItem, in any case, gives the canonical word and the same bytes in the command line, the markdown link, the `<fs-object>`, the workflow step and the MCP call",
        )
    } else {
        red(format!(
            "PARTLY wired: createItem gives the canonical word and the same bytes in the command line, the markdown link, the `<fs-object>` and the workflow step; not in {}; the program file names no command word",
            missing.join(", ")
        ))
    }
}
