//! The worked examples of every command, and what the tests need to run them.

use super::*;

/// A worked example of every command, by the command's name. The examples run from the
/// crate's root, read the files in `examples/` and write drawings into `drawings/`.
pub const EXAMPLES: &[(&str, &str)] = &[
    ("info", "info examples/brackenholme.toml"),
    ("plan", "plan examples/brackenholme.toml"),
    ("schedule", "schedule examples/brackenholme.toml"),
    ("cost", "cost examples/saltcote.toml"),
    ("check", "check examples/brackenholme.toml"),
    ("breaks", "breaks examples/brackenholme-breaks.csv --fibre manila --size \"24 mm\""),
    ("log", "log examples/brackenholme-log.toml"),
    ("report", "report examples/saltcote.toml"),
    ("convert", "convert \"120 fathom\" m"),
    ("show", "show \"3 in circ\""),
    ("fibres", "fibres --sort strength"),
    ("fibre", "fibre manila"),
    ("yarn", "yarn --fibre hemp --count \"300 ft/lb\" --curve"),
    ("measure", "measure --size \"3 in circ\" --lays 10 --over \"28 in\""),
    ("design", "design --fibre manila --size \"24 mm\""),
    ("walk", "walk --fibre hemp --size \"24 mm\" --walk \"1000 ft\""),
    ("hooks", "hooks --fibre manila --size \"24 mm\" --length \"120 fathom\""),
    ("strength", "strength --fibre manila --size \"24 mm\" --end \"eye splice\" --use lifting"),
    ("knots", "knots"),
    ("stretch", "stretch --fibre nylon --size \"16 mm\" --length \"20 m\" --drop \"80 kg\" --fall \"2 m\""),
    ("splice", "splice --fibre manila --size \"24 mm\" --ends eye,back --eye \"300 mm\" --finished \"10 m\""),
    ("coil", "coil --fibre manila --size \"24 mm\""),
    ("reel", "reel --fibre polyester --size \"16 mm\" --flange \"1 m\" --barrel \"400 mm\" --width \"600 mm\""),
    ("tar", "tar --fibre hemp --size \"20 mm\" --length \"60 m\" --level full"),
    ("braid", "braid --fibre polyester --size \"24 mm\" --strands 8"),
    ("compare", "compare --size \"24 mm\""),
    ("draw", "draw --fibre manila --size \"24 mm\" --view side --svg drawings/side.svg"),
    ("size", "size --fibre manila --load \"5 kN\" --use lifting --end \"eye splice\""),
    ("explain", "explain after-turn"),
    ("list", "list splices"),
    ("new", "new --name \"Lower Walk\" --walk \"250 m\""),
    ("examples", "examples"),
    ("identify", "identify --size \"20 mm\" --weight \"27 kg/100m\" --sinks"),
    ("weigh", "weigh --fibre manila --mass \"84 kg\" --length \"120 fathom\""),
    ("match", "match --fibre hemp --size \"3 in circ\" --old-lay \"2.4 in\""),
    ("quote", "quote examples/brackenholme.toml --fibre hemp --size \"20 mm\" --length \"30 m\" --count 2 --ends eye,back --eye \"300 mm\" --tarred half"),
    ("wet", "wet --fibre manila --size \"24 mm\" --length \"20 m\""),
    ("top", "top --fibre manila --size \"24 mm\" --laying \"30 rpm\""),
    ("spin", "spin --fibre hemp --count \"300 ft/lb\" --yarns 84 --walk \"300 m\""),
    ("serve", "serve --fibre hemp --size \"24 mm\" --length \"2 m\""),
    ("grommet", "grommet --fibre manila --size \"16 mm\" --inside \"200 mm\""),
];

/// Split an example into its words, honouring double quotes.
pub fn words(example: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut word = String::new();
    let mut quoted = false;
    let mut any = false;
    for c in example.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                any = true;
            }
            ' ' if !quoted => {
                if any {
                    out.push(std::mem::take(&mut word));
                    any = false;
                }
            }
            _ => {
                word.push(c);
                any = true;
            }
        }
    }
    if any {
        out.push(word);
    }
    out
}

/// The names of every command, as the parser knows them.
pub fn command_names() -> Vec<String> {
    use clap::CommandFactory;
    Cli::command()
        .get_subcommands()
        .map(|c| c.get_name().to_string())
        .collect()
}
