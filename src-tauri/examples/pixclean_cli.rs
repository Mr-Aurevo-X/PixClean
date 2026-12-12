// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
// Author: Mr-Aurevo-X | https://github.com/Mr-Aurevo-X

//! Dev/test helper: run PixClean's metadata engine without the GUI.
//!
//! cargo run --example pixclean_cli -- analyze|meta|strip <file>...
//! cargo run --example pixclean_cli -- edit <file> '<edits json>'

use std::path::Path;

use pixclean_lib::meta;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (cmd, rest) = args
        .split_first()
        .expect("usage: analyze|meta|strip|edit <file>...");
    let out = match cmd.as_str() {
        "analyze" => serde_json::json!(meta::analyze_many(rest)),
        "meta" => serde_json::json!(rest
            .iter()
            .map(|p| meta::read_metadata(Path::new(p))
                .unwrap_or_else(|e| serde_json::json!({"ok": false, "error": e})))
            .collect::<Vec<_>>()),
        "strip" => serde_json::json!(rest
            .iter()
            .map(|p| meta::strip(Path::new(p))
                .unwrap_or_else(|e| serde_json::json!({"ok": false, "error": e})))
            .collect::<Vec<_>>()),
        "edit" => {
            let edits: meta::Edits = serde_json::from_str(&rest[1]).expect("edits json");
            meta::save_with_edits(Path::new(&rest[0]), &edits)
                .unwrap_or_else(|e| serde_json::json!({"ok": false, "error": e}))
        }
        _ => panic!("unknown command {cmd}"),
    };
    println!("{}", serde_json::to_string_pretty(&out).unwrap());
}
